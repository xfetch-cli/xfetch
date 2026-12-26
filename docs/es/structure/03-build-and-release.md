# <a id="03-build-and-release"></a>03 Compilación y release

Este capítulo documenta cómo se compila, prueba y publica el binario núcleo:
las entradas del paquete y de la cadena de herramientas, las features de Cargo,
los scripts locales, las compuertas de GitHub Actions, la matriz de release,
los instaladores y las atribuciones generadas. Los pasos de las tareas de
usuario están en [../guides/INSTALLATION.md](../guides/INSTALLATION.md) y
[../guides/UNINSTALLATION.md](../guides/UNINSTALLATION.md).

## <a id="package-and-toolchain"></a>Paquete y cadena de herramientas

- El paquete `xfetch-cli` compila el binario `xfetch` desde `src/main.rs`.
- Edición 2024, MSRV `rust-version = "1.98.0"`, licencia GPL-3.0-only.
- `rust-toolchain.toml` selecciona `stable` con los componentes `rustfmt` y
  `clippy`.
- La CI comprueba la MSRV con `cargo +1.98.0 check --locked --all-targets`.
  Las compilaciones de release fijan Rust 1.98.1. El desarrollo local puede
  usar stable, pero el código debe compilar en 1.98.0.
- `Cargo.toml` no define tablas `[profile.*]` personalizadas, así que las
  compilaciones de release usan el perfil de release predeterminado de Cargo.

### <a id="api-dependency"></a>Dependencia de la API

`Cargo.toml` depende de cuatro crates del checkout hermano `xfetch-cli/api`
mediante ruta más requisitos de versión publicada:

| Crate | Ruta | Versión |
| --- | --- | --- |
| `xfetch-plugin-api` | `../api/crates/plugin-api` | 0.3.3 |
| `xfetch-extension-api` | `../api/crates/extension-api` | 0.3.3 |
| `xfetch-effect-api` | `../api/crates/effect-api` | 0.3.3 |
| `xfetch-layer-api` | `../api/crates/layer-api` | 0.3.3 |

La disposición esperada del checkout es:

```text
xfetch-cli/
├── api/
└── xfetch/
```

Un clon independiente no puede compilar hasta que se obtenga `../api`. La CI,
los flujos de trabajo de release, el flujo de trabajo de auditoría e
`install.sh` obtienen el commit fijado
`83ed863cd3c8bce79c2a5a94022959be24bb6abb` (xfetch-api 0.3.3). Actualice esa
referencia junto con las versiones de los crates de la API en `Cargo.toml`.
`install.sh` acepta `XFETCH_API_REF` para sobrescribirla en pruebas locales.
`.cargo/config.toml` establece `[net] git-fetch-with-cli = true`.

`Cargo.lock` está confirmado en el repositorio y los comandos de la CI usan
`--locked`.

## <a id="features-and-runtime-layers"></a>Features y capas de entorno de ejecución

`Cargo.toml` declara una feature opcional, habilitada de forma predeterminada:

```toml
[features]
default = ["update"]
update = ["dep:tar", "dep:zip", "dep:self-replace"]
```

- `src/main.rs` condiciona `mod update` con `#[cfg(feature = "update")]`.
- `src/cli/update_cmd/mod.rs` selecciona un actualizador funcional con la
  feature y un stub `unavailable` sin ella.
  `cargo test --locked --no-default-features` cubre esa compilación.
- Dependencias opcionales específicas del objetivo: `tar` solo en Unix; `zip`
  y `self-replace` solo en Windows. `windows-sys` es solo para Windows y
  admite las sondas nativas en `src/info/platform/windows/`.
- `xfetch build-info` informa las flags `update`, `encryption` y `color`; su
  salida de texto imprime `guest runtime: layer-provided`.

Las capas de entorno de ejecución de invitados (guest runtime layers) no son
features de Cargo. El núcleo contiene solo la interfaz genérica (seam)
`src/addons/runtime/` (descubrimiento de proveedores, protocolo
`xfetch-runtime/1`, operaciones del proveedor). El motor de WebAssembly, WIT,
los manifiestos, la política y las herramientas de `wasm` viven en
`xfetch-layers/wasm` y se instalan bajo demanda con `xfetch install wasm` o
`xfetch layer install wasm`. Los archivos comprimidos de release del núcleo
contienen el binario `xfetch` además de `LICENSE` y `README.md`; no se
empaqueta ningún binario de capa.

Para el código opcional nuevo, mantenga `cargo check --no-default-features`
funcionando, según la regla de features en
[01 Arquitectura](01-architecture.md#architectural-constitution).

## <a id="local-scripts"></a>Scripts locales

| Script | Propósito |
| --- | --- |
| `scripts/ci.sh` | CI local en Linux/macOS: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` |
| `scripts/ci.ps1` | Las mismas tres comprobaciones en PowerShell para Windows |
| `scripts/bench-windows.ps1` | Flujo de benchmarks para Windows (xfetch frente a fastfetch, latencia por sonda, herramientas fetch y huella); imprime Markdown y puede guardarlo con `-OutFile` |
| `scripts/bench-linux.sh` | Flujo de benchmarks para Linux (xfetch frente a fastfetch, latencia por sonda, herramientas fetch y huella); necesita un compilador de C para el arnés de tiempos/RSS y fastfetch; imprime Markdown y puede guardarlo con `--out` |
| `scripts/ci-windows.sh` | `cargo check` y `cargo clippy` con objetivo cruzado para `x86_64-pc-windows-gnu` desde Linux/macOS; requiere `rustup target add x86_64-pc-windows-gnu`. Solo check/clippy: no enlazan y las pruebas necesitan un host Windows |
| `scripts/test-cli-sandbox.sh` | Comprobación manual de extremo a extremo contra un binario de release en un sandbox temporal aislado `HOME`/`XDG`; no forma parte de `cargo test` |
| `scripts/generate_attributions.py` | Regenera la tabla de atribuciones de dependencias; véase abajo |
| `.github/scripts/sync_roadmap.py` | Sincroniza `ROADMAP.md` con las incidencias (issues) de GitHub para el flujo de trabajo manual de la hoja de ruta (roadmap) |

`scripts/ci.sh` no ejecuta `cargo audit`, `--no-default-features`, la
comprobación de MSRV ni el script de sandbox. Ejecútelos por separado (consulte
[04 Desarrollo](04-development.md#local-verification-commands)).

## <a id="ci-workflows"></a>Flujos de trabajo de CI

| Flujo de trabajo | Disparadores | Propósito |
| --- | --- | --- |
| `.github/workflows/rust-tests.yml` | Push a `main`, pull requests, manual | Formato, clippy, pruebas, MSRV, cobertura |
| `.github/workflows/security-audit.yml` | Push a `main`, pull requests, lunes a las 06:17 UTC | `cargo audit --deny warnings` |
| `.github/workflows/release.yml` | Push de etiqueta `v*`, entrada manual de etiqueta | Compuerta de release, compilaciones por objetivo, sumas de verificación, firma, release de GitHub |
| `.github/workflows/auto-release.yml` | Push a `main`, manual | Etiqueta la versión de `Cargo.toml` y despacha `release.yml` |
| `.github/workflows/roadmap-sync.yml` | Solo manual | Sincroniza `ROADMAP.md` con las incidencias |

Todos los flujos de trabajo de Rust obtienen `../api` en el `API_REF` fijado y
fijan las GitHub Actions por SHA de commit.

### <a id="test-workflow-jobs"></a>Trabajos del flujo de trabajo de pruebas

- **Linux (`test`):** `cargo fmt --all --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test --locked`.
- **macOS Intel (`macos-tests`, `macos-15-intel`) y macOS ARM64
  (`macos-arm64-tests`, `macos-latest`):** clippy y `cargo test --locked`.
- **Windows (`windows-tests`):** pruebas del actualizador con
  `cargo test --locked --no-default-features --features update --bin xfetch update::`,
  luego `cargo test --locked`, luego clippy.
- **MSRV (`msrv`):** instala Rust 1.98.0 con un perfil mínimo y ejecuta
  `cargo +1.98.0 check --locked --all-targets`.
- **Cobertura (`coverage`):** instala `cargo-llvm-cov` 0.9.2 y ejecuta
  `cargo llvm-cov --locked --lcov --output-path lcov.info`, y sube el archivo
  LCOV como artefacto. No se aplica ningún umbral de cobertura.

### <a id="gates-summary"></a>Resumen de compuertas

- **Formato:** `cargo fmt --all --check` (trabajo de prueba de Linux y scripts
  locales).
- **Lint:** `cargo clippy --all-targets -- -D warnings` en Linux, macOS y
  Windows.
- **Pruebas:** `cargo test --locked` en Linux, macOS (x86_64 y arm64) y
  Windows.
- **Sin features predeterminadas:** `cargo test --locked --no-default-features`
  local; la CI ejecuta el subconjunto del actualizador de Windows sin features
  predeterminadas.
- **MSRV:** `cargo +1.98.0 check --locked --all-targets`.
- **Auditoría:** `cargo audit --deny warnings` con `cargo-audit` 0.22.2 en pull
  requests, pushes a `main`, semanalmente y en la compuerta de release.
- **Cobertura:** artefacto LCOV, informativo.
- **Documentación:** no se configuró ninguna compilación de documentación,
  comprobación de enlaces ni comprobación de deriva (drift) automatizada
  (registrado como riesgo en
  [05 Candidatos y fronteras](05-candidates-and-boundaries.md#prioritized-risks)).

## <a id="release-process"></a>Proceso de release

1. **Actualización de versión.** Actualice la versión de `xfetch-cli` en
   `Cargo.toml` y `Cargo.lock`. `auto-release.yml` lee la versión de
   `Cargo.toml`, valida la forma semver, verifica que `Cargo.lock` tenga la
   misma versión de `xfetch-cli`, crea la etiqueta `v<version>` en el commit
   enviado si no existe, y despacha `release.yml` en `main` con esa etiqueta.
2. **Compuerta de release (`release.yml`).** Antes de cualquier compilación, la
   compuerta falla a menos que:
   - cada versión de dependencia de la API del núcleo en `Cargo.toml` coincida
     con `../api/crates/<crate>/Cargo.toml`, y esa versión exacta ya esté
     publicada en crates.io (para que `cargo install xfetch-cli` pueda
     resolverla);
   - el commit etiquetado sea un ancestro de `origin/main`;
   - la versión de la etiqueta coincida con `Cargo.toml`;
   - `cargo test --locked` pase con Rust 1.98.1;
   - `cargo audit --deny warnings` pase con `cargo-audit` 0.22.2.
3. **Matriz de compilación.** Cada objetivo se compila con
   `cargo +1.98.1 build --release --locked --target <target>`.

   | Objetivo | Runner | Archivo comprimido |
   | --- | --- | --- |
   | `x86_64-unknown-linux-gnu` | `ubuntu-22.04` | `.tar.gz` |
   | `aarch64-unknown-linux-gnu` | `ubuntu-24.04-arm` | `.tar.gz` |
   | `x86_64-unknown-linux-musl` | `ubuntu-latest` | `.tar.gz` |
   | `x86_64-apple-darwin` | `macos-15-intel` | `.tar.gz` |
   | `aarch64-apple-darwin` | `macos-latest` | `.tar.gz` |
   | `x86_64-pc-windows-msvc` | `windows-latest` | `.zip` |

   La compilación musl instala `musl-tools`. Cada archivo comprimido empaqueta
   el binario (`xfetch` o `xfetch.exe`), `LICENSE` y `README.md`; Unix usa
   `tar -czf`, Windows usa el 7-Zip del runner porque el `tar` de Git Bash no
   puede escribir archivos zip.
4. **Sumas de verificación.** El trabajo `checksums` valida que cada archivo
   comprimido contenga el binario esperado y escribe `SHA256SUMS`.
5. **Firma y procedencia.** El trabajo `sign` firma `SHA256SUMS` con OIDC sin
   claves (keyless) de cosign (`SHA256SUMS.bundle`) y crea atestaciones de
   procedencia de compilación para todos los archivos comprimidos.
6. **Publicación.** El trabajo `release` se ejecuta en el entorno `release`,
   verifica la identidad y el emisor del certificado de cosign, comprueba
   `sha256sum -c SHA256SUMS` y publica un release de GitHub con los archivos
   comprimidos, `SHA256SUMS` y `SHA256SUMS.bundle`. Los revisores requeridos
   para el entorno `release` son un ajuste del repositorio; YAML no puede
   exigirlos.

El flujo de trabajo publica los artefactos del release de GitHub. No ejecuta
`cargo publish`; en su lugar, la compuerta verifica que los crates de la API
para las versiones fijadas ya estén en crates.io.

## <a id="installers"></a>Instaladores

- `install.sh` compila desde el código fuente en Linux y macOS: detecta el SO,
  la arquitectura, la distribución y entornos Android/Termux/proot-distro;
  instala dependencias del sistema faltantes solo tras confirmación
  (`--install-deps` o `--yes` autorizan de antemano las ejecuciones no
  interactivas; sudo se usa solo para ese paso); instala Rust mediante rustup
  si cargo/rustc falta o es anterior a 1.98; asegura que `../api` esté en
  `API_REF`; ejecuta
  `CARGO_NET_GIT_FETCH_WITH_CLI=true cargo build --release --locked`; instala
  el binario en `${PREFIX:-$HOME/.local}/bin`; genera una configuración inicial
  con `xfetch --gen-config` cuando no existe ninguna; actualiza los archivos rc
  del shell de forma idempotente; verifica `xfetch --version`; imprime un
  resumen. `--local` instala desde el checkout actual; otras flags cubren el
  prefijo, los directorios bin/config, PATH, la omisión de la configuración y
  la omisión de la compilación (`--no-cargo-install`).
- `install.ps1` es el instalador desde código fuente para Windows; obtiene
  `../api` y ejecuta `cargo install --locked --path .`. `install-prebuilt.sh` e
  `install-prebuilt.ps1` descargan archivos comprimidos de release. Los
  instaladores precompilados obtienen y verifican `SHA256SUMS`; a partir de
  v1.0.1, la ausencia de `SHA256SUMS.bundle` aborta a menos que se sobrescriba
  explícitamente, y el paquete (bundle) se verifica con cosign cuando cosign
  está disponible (`--require-signature` / `-RequireSignature` lo hacen
  obligatorio).
- `uninstall.sh` y `uninstall.ps1` eliminan los archivos instalados;
  `xfetch self-uninstall` elimina el binario y, opcionalmente, la
  configuración, la caché y los datos (`src/cli/uninstall_cmd/`).

`install.sh` todavía conserva flags de la era Android del periodo con Wasm en
el núcleo; consulte
[05 Candidatos y fronteras](05-candidates-and-boundaries.md#known-debt-to-pay-down).

## <a id="attributions-regeneration"></a>Regeneración de atribuciones

`scripts/generate_attributions.py` es un ayudante de mantenimiento local, no
forma parte de la compilación:

```bash
python3 scripts/generate_attributions.py
```

Ejecuta `cargo metadata --format-version 1 --locked`, recorre las dependencias
de tiempo de ejecución del conjunto de features predeterminado en las
plataformas admitidas (omitiendo las dependencias de desarrollo y de
compilación), y escribe una tabla ordenada con crate, versión, licencia,
directa sí/no, y enlace al repositorio o a crates.io. También emite notas de
licencia para los crates con licencia solo bajo LGPL (sin alternativa ` OR `).

El archivo generado se escribe directamente en
[../guides/ATTRIBUTIONS.md](../guides/ATTRIBUTIONS.md); su encabezado indica
el comando de regeneración. El espejo en español vive en
[../../es/guides/ATTRIBUTIONS.md](../../es/guides/ATTRIBUTIONS.md).

Cuando cambien las dependencias, actualice `Cargo.lock`, regenere la tabla de
atribuciones y ejecute la compuerta de auditoría.

## <a id="documentation-structure"></a>Estructura de la documentación

No hay generador de sitio estático ni trabajo de compilación de
documentación: la documentación es Markdown simple bajo `docs/` que se
renderiza desde el repositorio, y el único documento generado es la tabla de
atribuciones.

- [`docs/README.md`](../../README.md) indexa ambos idiomas.
- [`docs/en/structure.md`](../estructura.md) es el mapa en inglés; sus capítulos
  viven en `docs/en/structure/`.
- `docs/en/guides/` contiene las 16 guías de usuario y autor.
- `docs/es/` refleja el mapa, los capítulos y las guías.

La disposición y las reglas objetivo se definen en
[01 Arquitectura](01-architecture.md#documentation-layout-target); los archivos
y audiencias actuales se mapean en
[02 Diseño del código](02-code-layout.md#documentation-layout).

## <a id="related-documents"></a>Documentos relacionados

- [../guides/INSTALLATION.md](../guides/INSTALLATION.md)
- [../guides/UNINSTALLATION.md](../guides/UNINSTALLATION.md)
- [../guides/ATTRIBUTIONS.md](../guides/ATTRIBUTIONS.md)
- [docs/README.md](../../README.md)
- [../structure.md](../estructura.md)
