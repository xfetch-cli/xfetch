# <a id="04-development"></a>04 Desarrollo

Este capítulo es la lista de verificación de trabajo para cambiar el núcleo:
dónde va el código, cómo agregar un módulo, un comando de CLI o una capa de
entorno de ejecución de invitados, qué pruebas y documentación se requieren,
qué comandos ejecutar antes de declarar el trabajo terminado y cómo preparar
un pull request.

## <a id="before-you-start"></a>Antes de empezar

- Haga checkout de `xfetch-cli/api` junto a `xfetch-cli/xfetch` en el
  `API_REF` fijado (consulte [03 Compilación y release](03-build-and-release.md#api-dependency)).
  El crate no compila sin `../api`.
- Use una cadena de herramientas de Rust que cumpla MSRV 1.98.0 (edición 2024).
  El trabajo de MSRV de CI usa 1.98.0; las compilaciones de release usan 1.98.1.
- Cree la rama a partir del `dev` más reciente y abra pull requests contra
  `dev`; `main` es la rama de release (consulte
  [Higiene de commits y PR](#commit-and-pr-hygiene)).

## <a id="adding-code-checklist"></a>Lista de verificación para agregar código

- Siga el [Modelo de estructura objetivo](01-architecture.md#target-structure-model):
  coloque el comportamiento nuevo en la carpeta de la capacidad que lo posee;
  cuando un archivo supere las 100 líneas de lógica o mezcle flujos de trabajo,
  conviértalo en una carpeta con su mismo nombre con una fachada `mod.rs` e
  hijos enfocados por responsabilidad, recurriendo a cualquier profundidad
  cuando un hijo crezca.
- Reexporte solo la superficie interna del crate acotada que los llamadores
  necesiten.
- Agregue pruebas unitarias junto al módulo y pruebas de integración de CLI
  para los contratos visibles para el usuario. Las pruebas de integración de
  invitados y capas pertenecen al repositorio de la capa de entorno de
  ejecución.
- Mantenga los `cfg` de plataforma en los bordes de plataforma.
- No agregue dependencias de capas inferiores a `cli`/`ui` y no duplique la
  lógica del ciclo de vida de complementos. Enrute los artefactos invitados a
  través de `src/addons/runtime/`; nunca enlace un motor de invitados concreto
  de vuelta al núcleo.
- Actualice la documentación en inglés y el espejo en español cuando cambien
  los contratos o la estructura: capítulos de estructura para cambios de
  reglas, disposición, compilación y deuda; guías para comandos, flags y claves
  de configuración visibles para el usuario; instantáneas de ayuda para la
  salida de CLI; `CHANGELOG.md` para cambios de release visibles para el
  usuario.
- Ejecute la compuerta de verificación completa antes de declarar el trabajo
  terminado.

## <a id="adding-a-module"></a>Agregar un módulo

1. Elija la carpeta de la capacidad que lo posee bajo `src/` (`config`, `info`,
   `ui`, `addons`, `cli`, ...). Nombre el archivo o la carpeta según la
   responsabilidad, no un cajón de sastre genérico.
2. Si el archivo tiene más de 100 líneas de lógica o mezcla flujos de trabajo,
   cree una carpeta con su mismo nombre con una fachada `mod.rs` delgada y
   divida los hijos por responsabilidad. Repita de forma recursiva cuando un
   hijo crezca.
3. Conéctelo desde el `mod.rs` padre: declare el submódulo y reexporte solo lo
   que los llamadores necesiten. Por defecto, privado; use `pub(super)` para
   ayudantes del padre o de módulos hermanos y `pub(crate)` para la API interna.
4. Mantenga la dirección de dependencias hacia dentro: las capas inferiores
   (`config`, `info`, `addons`, `update`) no deben depender de `cli`,
   `cli::tui` ni de ayudantes de presentación.
5. Coloque las pruebas unitarias junto al módulo (`tests.rs` o `tests/`) y
   mantenga los detalles específicos de plataforma en los bordes de plataforma.
6. Si el módulo cambia la disposición documentada, actualice
   [02 Diseño del código](02-code-layout.md); si agrega o mueve una frontera de
   capacidad, actualice
   [05 Candidatos y fronteras](05-candidates-and-boundaries.md).

## <a id="adding-a-cli-command"></a>Agregar un comando de CLI

1. Agregue la definición de clap bajo `src/cli/args/`: los grupos de comandos
   raíz viven en `args/root/commands/{addons,catalog,operations,packages}.rs`;
   el análisis compartido y la normalización de ayuda viven en `args/parse/`.
2. Despáchalo desde `src/cli/dispatch/`: `commands.rs` enruta los grupos de
   comandos de nivel superior y el gancho de la capa de subcomandos externos;
   los flags tempranos, los flags de mantenimiento y el fetch predeterminado
   tienen sus propios archivos de despacho.
3. Coloque el manejador en `src/cli/<command>/` y componga desde él las capas
   inferiores. Asigne los errores a `XFetchError` con los códigos de salida
   estables en `src/error.rs`; nunca llame a `process::exit` fuera de
   `exit_on_error`.
4. Para la salida JSON, use `src/cli/output/` con `JSON_SCHEMA_VERSION` y
   mantenga las cargas útiles legibles por máquina en stdout y los
   registros/progreso en stderr. Actualice `src/cli/schema_cmd/` cuando cambie
   una salida legible por máquina documentada.
5. Actualice `tests/help_snapshots.rs` y `tests/snapshots/` para cambios de
   ayuda o de salida determinista. La salida de ayuda es solo ASCII y no debe
   contener emojis (lo exige la prueba de instantáneas).
6. Actualice la guía correspondiente en `docs/en/guides/CLI.md` (además del
   espejo en español) y cualquier guía de configuración cuyas claves cambien.
   Actualice el mapa de módulos en [02 Diseño del código](02-code-layout.md) si
   agregó un nuevo módulo de comando.

## <a id="adding-a-guest-runtime-layer"></a>Agregar una capa de entorno de ejecución de invitados

Los entornos de ejecución de invitados son capas externas. El núcleo debe
mantenerse agnóstico de los formatos concretos de invitados; la capa de ejemplo
es `xfetch-layers/wasm`.

1. **Mantenga el núcleo genérico.** No agregue un crate de motor ni una
   dependencia a `Cargo.toml`, no agregue una feature de Cargo al estilo de
   `wasm` y no agregue lógica específica de formato a `src/`. La única
   superficie del núcleo es `src/addons/runtime/`: el descubrimiento de
   proveedores bajo `provider/`, el sobre (envelope) `xfetch-runtime/1` bajo
   `protocol/` y las operaciones bajo `operations/` (`detect`, `describe`,
   `execute`, `name`, `install/`, `prebuilt/`).
2. **Cree el repositorio de la capa.** Una capa es un repositorio, un
   manifiesto y un comando de nivel superior (`xfetch <name> ...`) en la
   organización `xfetch-layers`. La capa posee su motor, su política, sus
   herramientas, su CI, sus releases y su documentación.
3. **Declare el proveedor en el manifiesto de la capa.** Un manifiesto de capa
   con un bloque `guest_runtime` anuncia el entorno de ejecución, por ejemplo
   la capa wasm:

   ```json
   {
     "manifest_version": 1,
     "name": "wasm",
     "kind": "layer",
     "runtime": "native",
     "entry": "run",
     "guest_runtime": {
       "id": "wasm",
       "protocol": 1,
       "extensions": ["wasm"],
       "magic_hex": "0061736d"
     }
   }
   ```

   El registro de proveedores del núcleo (`src/addons/runtime/provider/`) lee
   los manifiestos de capas instaladas, hace coincidir los bloques
   `guest_runtime` e ignora las versiones de protocolo mal formadas o
   incompatibles.
4. **Implemente el protocolo del proveedor.** El binario proveedor de la capa
   habla líneas JSON por stdin/stdout. Las solicitudes llevan
   `protocol: "xfetch-runtime/1"`, una `operation` y `args`; las respuestas son
   un objeto JSON con `protocol`, `ok` y `result` o `error`. Las operaciones
   del núcleo se asignan a `detect`, `describe`, `execute`, `install_file`,
   `download_install`, `install_source`, `name_from_path`, `prebuilt_resolve`
   y `prebuilt_install`. Los artefactos invitados se reconocen por el prefijo
   mágico o la extensión del manifiesto, nunca por una regla codificada en el
   núcleo.
5. **Enrute las familias a través de la interfaz genérica (seam).** `plugins`,
   `effects`, `extensions`, `commands`, `layers`, `addons/install/`,
   `addons/prebuilt/` e `install_support/source.rs` deben llamar a
   `crate::addons::runtime` en lugar de ramificar según un entorno de ejecución
   concreto. Los recibos registran el entorno de ejecución informado por el
   proveedor y conservan la compatibilidad histórica de nombres `.wasm`.
6. **Instale y descubra la capa.** `xfetch install <name>` es un alias de
   `xfetch layer install <name>` (`src/cli/dispatch/packages.rs`); la
   instalación reutiliza la infraestructura compartida de catálogo,
   precompilados, recibos y actualización en `src/addons/`. Agregue la ruta de
   la capa al repositorio `xfetch-layers/catalog` fuera de este repositorio.
   Sin la capa instalada, los complementos nativos siguen funcionando y las
   operaciones de artefactos invitados fallan con un error de instalación
   accionable.
7. **Pruebe ambos lados.** Agregue pruebas del protocolo del proveedor bajo
   `src/addons/runtime/tests/` y pruebas de extremo a extremo en el repositorio
   de la capa. Cubra el caso con la capa instalada y el caso sin ella. Cualquier
   cambio en el bloque del manifiesto o en el protocolo del sobre incrementa la
   versión y actualiza ambos lados.
8. **Documente la frontera.** Actualice
   [05 Candidatos y fronteras](05-candidates-and-boundaries.md#boundaries-core-and-optional-guest-runtime-layers),
   [03 Compilación y release](03-build-and-release.md#features-and-runtime-layers)
   y las guías `WASM.md` y `LAYERS.md` en inglés y español. No agregue una
   dependencia de release del núcleo ni una feature para la capa.

## <a id="tests-and-documentation-rules"></a>Reglas de pruebas y documentación

### <a id="test-rules"></a>Reglas de pruebas

- Las pruebas unitarias viven junto al módulo en `tests.rs` o `tests/`.
- Las pruebas de integración de CLI viven en `tests/` (`cli.rs`, `share_mode.rs`,
  `help_snapshots.rs` más `snapshots/`); manejan el binario compilado con
  directorios `HOME`/`XDG` aislados.
- Los cambios de ayuda y de salida determinista requieren regenerar o
  actualizar las instantáneas en `tests/snapshots/`.
- `scripts/test-cli-sandbox.sh` es una comprobación manual del binario de release
  y no forma parte de `cargo test`.
- Una refactorización mantiene la compuerta completa en verde; no mezcle
  cambios de comportamiento en una refactorización solo estructural.

### <a id="documentation-rules"></a>Reglas de documentación

Responsable: el mantenedor que cambia el comportamiento o la estructura se
encarga de la actualización correspondiente de la documentación en el mismo
cambio; los revisores contrastan la fila relevante con el diff.

| Artefacto | Nivel | Audiencia principal | Disparador de actualización |
| --- | --- | --- | --- |
| Comentarios y comentarios de documentación en `src/**` | L0 | Mantenedores que leen código | Cualquier edición del archivo |
| `docs/en/structure/*.md` | L2/L4 | Mantenedores, contribuidores, revisores | Cambio en reglas de arquitectura, disposición de módulos, CI, dependencias, compilación/release o deuda/fronteras |
| `docs/en/structure.md` | L2 | Mantenedores, contribuidores | Capítulo agregado, renombrado o eliminado; cambios en el conjunto de guías |
| `docs/en/guides/*.md` | L3 | Usuarios, autores de complementos, operadores | Cambio de release o de comportamiento/flag/clave de configuración |
| Espejos `docs/es/**` | L2/L3 | Lectores en español | El mismo cambio que la fuente en inglés |
| `docs/README.md` | L2 | Todos los lectores | Guía o capítulo agregado, renombrado o eliminado |
| `tests/snapshots/*` | Instantánea de contrato L3 | Usuarios de CLI, CI | Cambio en la ayuda de CLI o en la salida determinista |
| `docs/en/guides/ATTRIBUTIONS.md` | Referencia L3 | Revisores de licencias | Cambio en `Cargo.lock` o en dependencias |

- El inglés es la fuente de autoría. Actualice el espejo en español en el mismo
  cambio; los capítulos de estructura en español viven bajo `es/structure/` y el
  mapa es `es/estructura.md`.
- Un hecho, un solo lugar. Los capítulos de estructura poseen reglas,
  disposición, compilación/release y deuda; las guías poseen pasos de tarea,
  flags y claves de configuración. Enlace entre ellos, no copie.
- El código posee el comportamiento, las pruebas poseen la intención, el
  historial posee la justificación. No repita el código línea por línea; los
  comentarios L0 explican invariantes y el porqué.
- Sin Markdown en `src/`. La documentación vive bajo `docs/`.
- La salida de ayuda y la documentación no contienen emojis; la salida de ayuda
  es solo ASCII.
- El contenido generado (atribuciones de dependencias, instantáneas de ayuda) se
  regenera desde su fuente, nunca se edita a mano.
- Marque explícitamente los comandos no verificados o las incógnitas; no las
  suavice convirtiéndolas en prosa segura.
- Lo que no se duplica aquí: la referencia completa de flags vive en
  [../guides/CLI.md](../guides/CLI.md) y la ayuda de clap; las claves de
  configuración viven en
  [../guides/CONFIGURATION.md](../guides/CONFIGURATION.md) y el modelo de
  configuración; los contratos por símbolo viven en el código y en los
  comentarios de documentación; el historial de releases vive en `CHANGELOG.md`.

## <a id="local-verification-commands"></a>Comandos de verificación local

Ejecute desde la raíz del repositorio `xfetch` con `../api` clonado:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo test --locked --no-default-features
cargo audit --deny warnings
bash scripts/ci.sh
```

Notas:

- `cargo audit` requiere `cargo-audit` (CI fija 0.22.2).
- `bash scripts/ci.sh` ejecuta solo `cargo fmt --all --check`, clippy y
  `cargo test`. No ejecuta audit, la prueba con `--no-default-features`, la
  comprobación de MSRV ni el script de sandbox.
- Windows: `scripts/ci.ps1`. Compilación cruzada desde Linux/macOS:
  `bash scripts/ci-windows.sh` después de
  `rustup target add x86_64-pc-windows-gnu` (solo check y clippy; las pruebas
  necesitan un host Windows).
- MSRV: `cargo +1.98.0 check --locked --all-targets`.
- Comprobación de extremo a extremo en sandbox:
  `cargo build --release --locked && bash scripts/test-cli-sandbox.sh`
  (`HOME`/`XDG` temporales aislados; inicia un servidor HTTP local de Python
  para las comprobaciones del catálogo cuando existen repositorios hermanos de
  temas/logos).
- Equivalentes en CI: `.github/workflows/rust-tests.yml` ejecuta formato,
  clippy, pruebas, MSRV y cobertura; `.github/workflows/security-audit.yml`
  ejecuta la auditoría. Consulte
  [03 Compilación y release](03-build-and-release.md#ci-workflows).

## <a id="commit-and-pr-hygiene"></a>Higiene de commits y PR

- **Modelo de ramas:** `dev` es la rama de integración; abra cada pull request
  contra `dev`. `main` es la rama de release; los mantenedores fusionan `dev`
  en `main` para los releases, y los PR de features o correcciones no apuntan a
  `main`.
- Empiece desde el `dev` más reciente:

  ```bash
  git fetch origin
  git checkout dev
  git pull origin dev
  git checkout -b feature/my-change
  ```

- Escriba código, comentarios, documentación y mensajes de commit en inglés.
- Mantenga los cambios enfocados; minimice las dependencias nuevas; siga el
  estilo existente (sin espacios en blanco finales, sangría coherente).
- Mantenga las refactorizaciones separadas de los cambios de comportamiento al
  saldar deuda.
- Actualice pruebas, documentación, instantáneas y `CHANGELOG.md` (para cambios
  de release visibles para el usuario) en el mismo pull request que el cambio
  de código.
- Ejecute la compuerta de verificación local antes de declarar el trabajo
  terminado y enumere los comandos que ejecutó en la descripción del pull
  request.
- La salida de ayuda y la documentación se mantienen simples: ayuda ASCII, sin
  emojis, sin lenguaje de marketing.

## <a id="related-documents"></a>Documentos relacionados

- [01 Arquitectura](01-architecture.md)
- [02 Diseño del código](02-code-layout.md)
- [03 Compilación y release](03-build-and-release.md)
- [05 Candidatos y fronteras](05-candidates-and-boundaries.md)
- [../guides/CLI.md](../guides/CLI.md)
- [../guides/CONFIGURATION.md](../guides/CONFIGURATION.md)
- [../guides/LAYERS.md](../guides/LAYERS.md)
- [../guides/WASM.md](../guides/WASM.md)
- [../../../CONTRIBUTING.md](../../../CONTRIBUTING.md)
