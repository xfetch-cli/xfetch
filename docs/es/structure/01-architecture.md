# <a id="01-architecture-and-programming-model"></a>01 Arquitectura y modelo de programación

Este capítulo define el modelo arquitectónico del binario núcleo de **xfetch**
y la estructura que sigue cada cambio. Es la referencia para decidir dónde
pertenece el código nuevo y para mantener los archivos pequeños y enfocados en
una responsabilidad a medida que la aplicación crece. El
[Modelo de estructura objetivo](#target-structure-model)
que aparece abajo es el modelo que debe seguir cada módulo nuevo, cada
refactorización y cada limpieza; el árbol actual converge a él de forma
progresiva.

## <a id="current-baseline"></a>Línea de base actual

- El crate es solo de binario: `xfetch-cli` produce el binario `xfetch` desde
  `src/main.rs`, usa la edición 2024 de Rust, fija MSRV 1.98.0 y habilita
  `default = ["update"]`.
- En esta revisión el árbol contiene 1242 archivos `.rs`, y cada archivo está
  en el objetivo de 100 líneas o por debajo de él. No hay ninguna excepción de
  tamaño registrada actualmente.
- Los entornos de ejecución de invitados son capas externas. El núcleo conserva
  la interfaz genérica (seam) `src/addons/runtime/` (descubrimiento de
  manifiestos de capas instaladas, el protocolo JSON de proveedor
  `xfetch-runtime/1` y las operaciones del proveedor). El motor de WebAssembly,
  WIT, los manifiestos, la política y las herramientas de `wasm` viven en
  `xfetch-layers/wasm`. El núcleo no tiene dependencia de `wasmtime`, ni una
  feature de Cargo `wasm`, ni un subcomando `wasm` estático.
- `update` sigue siendo una feature (característica) de Cargo, habilitada por
  defecto.

## <a id="architectural-constitution"></a>Constitución arquitectónica

Estas reglas son estrictas a propósito. Si un cambio necesita una excepción,
regístrela en este capítulo y agregue un elemento de seguimiento en lugar de
ocultarla en el código.

1. **Primero la capacidad, después la sintaxis.** Las carpetas de nivel superior
   bajo `src/` poseen una capacidad (`config`, `info`, `ui`, `addons`, `update`,
   `cli`, `cli/tui`, ...). Dentro de una capacidad, divida por funcionalidad o
   responsabilidad (`app/keys/editor`, `fields/draft`, `preview/policy`), nunca
   por capa de sintaxis.

2. **Una responsabilidad por archivo; objetivo de 100 líneas por defecto.**
   Mantenga cada archivo en un máximo de 100 líneas de lógica/funciones. Un
   archivo que supere las 100 líneas, o que mezcle responsabilidades distintas,
   debe convertirse en una carpeta con el mismo nombre: `foo.rs` pasa a ser
   `foo/mod.rs` más archivos hijos enfocados. Solo el código repetitivo
   (boilerplate) inevitable (imports, declaraciones derive/Clap, tablas o datos
   generados) puede superar las 100 líneas, y la excepción se registra. Las
   pruebas viven junto al módulo en `tests.rs` o `tests/`.

3. **División recursiva por responsabilidad; la profundidad sigue la
   necesidad.** Si un archivo hijo vuelve a crecer, repita el mismo movimiento
   dentro de esa carpeta: `foo/bar.rs` pasa a ser `foo/bar/mod.rs` más hijos
   enfocados en responsabilidades. No hay un límite fijo de profundidad; las
   subcarpetas anidadas aparecen solo al dividir un archivo o una
   responsabilidad real, nunca como niveles vacíos creados de antemano. Los
   nombres de las carpetas describen la responsabilidad o subresponsabilidad
   (`probe`, `parse`, `render`, `install`, `manage`, `run`, `receipt`, ...), no
   cajones de sastre genéricos.

4. **`mod.rs` es una fachada.** Declara submódulos y reexporta la superficie
   interna acotada del crate que otros módulos necesitan. Conserva el cableado
   y el código de unión mínimo, no la lógica de negocio.

5. **La visibilidad es una frontera.** Por defecto, privado. Use `pub(super)`
   para ayudantes del padre o de módulos hermanos y `pub(crate)` solo para la
   API interna real. No amplíe la visibilidad solo porque el crate sea solo de
   binario.

6. **Las dependencias apuntan hacia dentro.** Dirección esperada:
   `main -> cli -> application/command modules -> domain and infrastructure`.
   Las capas inferiores (`config`, `info`, `addons`, `update`) no deben
   depender de `cli`/`cli::tui` ni de ayudantes de presentación.

7. **El modelo, la E/S y el renderizado están separados.** `config` modela y
   carga la configuración sin imprimir; `info` recopila sondas en `Info` sin
   formato de terminal; `ui` renderiza `Info + Config`; `cli` analiza y
   despacha. En la TUI, `App` mantiene el estado, los manejadores de teclas lo
   mutan y `draw` renderiza desde el estado. `PreviewCache` es la única frontera
   explícita de sonda/caché en la ruta de vista previa.

8. **Los errores pasan por un único tipo.** Los módulos devuelven
   `Result<T, String>` o resultados de dominio; los manejadores de comandos los
   convierten en `XFetchError` con códigos de salida estables (`src/error.rs`).
   Los ayudantes de dominio/UI no llaman a `process::exit`.

9. **Los detalles de plataforma permanecen en los bordes de plataforma.** El
   código `cfg` específico del SO pertenece a `info/platform/`, `ui/daemon/`,
   `ui/live/`, `ui/win_daemon/`, `ui/pidfile.rs`, `ui/terminal/`,
   `addons/install/platform/`, `cli/tui/platform/`, `update/platform/`, `update/provenance/` y `subprocess/`.
   La configuración y la lógica de dominio siguen siendo portables.

10. **Las familias de complementos comparten infraestructura.** Catálogo,
    artefactos precompilados, recibos, informes, modelos y lógica de
    actualización viven en `src/addons/`; `plugins`, `effects`, `extensions`,
    `commands` y `layers` poseen su runtime y los detalles de descubrimiento e
    instalación propios de su familia. La ejecución de invitados pasa por la
    interfaz genérica `src/addons/runtime/`; el núcleo nunca enlaza un motor de
    invitados concreto.

11. **Las fronteras de seguridad son explícitas.** Los complementos nativos se
    ejecutan sin sandbox y son de confianza; los complementos invitados aplican
    denegación por defecto (deny-by-default) bajo las capacidades y límites del
    manifiesto que impone su capa de entorno de ejecución instalada; los
    artefactos invitados se reconocen solo cuando un manifiesto de capa
    instalada declara un proveedor `guest_runtime` coincidente; las instalaciones
    remotas validan nombres/URLs, usan directorios temporales aislados y
    escrituras atómicas; las llamadas de red y de subproceso están acotadas con
    tiempos de espera del árbol de procesos.

12. **Las features son aditivas.** `update` es una feature de Cargo opcional
    habilitada por defecto (`default = ["update"]`); los entornos de ejecución
    de invitados (WebAssembly, etc.) se instalan bajo demanda como capas
    externas y no deben volver al núcleo. Mantenga
    `cargo check --no-default-features` funcionando para el código opcional
    nuevo.

13. **Las pruebas viajan con el código.** Las pruebas unitarias se quedan junto
    al módulo; los contratos visibles para el usuario obtienen pruebas de
    integración de CLI en `tests/`; las pruebas de integración de invitados y
    capas viven en el repositorio de la capa de entorno de ejecución. Las
    refactorizaciones mantienen la compuerta completa en verde.

La deuda conocida, los candidatos y los detalles de las fronteras se registran
en [05 Candidatos y fronteras](05-candidates-and-boundaries.md).

## <a id="target-structure-model"></a>Modelo de estructura objetivo

Este modelo es la definición de estructura que se debe seguir desde hoy en
adelante. Cada módulo nuevo, cada refactorización y cada limpieza se desarrolla
con estas reglas. La convergencia es progresiva: aplique el modelo cuando toque
un área; no cree carpetas vacías ni haga una reescritura de golpe (big-bang).

### <a id="recursive-split-by-responsibility"></a>División recursiva por responsabilidad

- Una carpeta posee una responsabilidad; una carpeta anidada posee una
  subresponsabilidad con un nombre concreto.
- Cuando un archivo tiene más de 100 líneas de lógica o mezcla flujos de
  trabajo, se reemplaza por una carpeta con su mismo nombre: `source/plan.rs`
  pasa a ser `source/plan/mod.rs` más archivos divididos por responsabilidad.
- Dentro de esa nueva carpeta, `mod.rs` es solo una fachada: declara submódulos
  y reexporta la superficie acotada. Sin lógica de negocio.
- Si uno de los archivos nuevos supera las 100 líneas, divídalo de la misma
  forma dentro de su propia carpeta; la recursión puede continuar a cualquier
  profundidad según sea necesario.
- Las subcarpetas se crean solo cuando hay contenido real que dividir; sin
  niveles vacíos ni anidamiento especulativo.
- Las excepciones por encima de 100 líneas son solo para código repetitivo
  (boilerplate) estructural (imports grandes, tablas derive/Clap, datos
  incrustados o generados) y deben justificarse y registrarse en este capítulo;
  los archivos con mucha lógica deben dividirse.

Ejemplo actual de la forma (`src/cli/tui/app/keys/`):

```text
src/cli/tui/app/keys/
├── mod.rs          fachada: despacho de handle_key + entrada de paste/filter
├── confirm.rs      confirmación de cambios sin guardar y flujo de salida
├── describe.rs     describe de comando/capa
├── dispatch/
├── editor/
├── filter/
├── modules/
├── navigation/
└── toggle/
```

### <a id="tests-siblings"></a>Pruebas hermanas

Las pruebas unitarias viven junto al módulo en un archivo hermano `tests.rs` o
una carpeta `tests/`, nunca en un árbol de pruebas separado a nivel de crate. Un
módulo que se convierte en carpeta conserva sus pruebas en la misma carpeta
(`tests.rs` o `tests/`). Las pruebas de integración a nivel de crate bajo
`tests/` cubren los contratos visibles para el usuario; consulte
[02 Diseño del código](02-code-layout.md#test-layout).

### <a id="no-markdown-in-src"></a>Sin Markdown en `src/`

Los archivos de código fuente solo llevan comentarios de código y comentarios de
documentación (notas L0 que explican invariantes y el porqué). La documentación
de diseño, uso y mantenimiento vive bajo `docs/`; no agregue archivos Markdown
dentro de `src/`.

### <a id="platform-folders"></a>Carpetas de plataforma

`src/info/platform/` sigue el mismo modelo recursivo por SO. Cada plataforma
conserva una fachada `mod.rs` delgada y una carpeta por dominio de sonda
(`battery/`, `datetime/`, `gpu/`, `live/`, `network/`, `packages/`, `software/`,
`version/`, `xpm/`, ...) con archivos concretos como `probe.rs`, `parse.rs`,
`render.rs` y `tests.rs` solo cuando esa responsabilidad existe. Los ayudantes
compartidos se quedan bajo `platform/shared/` agrupados por tema (`gpu/`,
`packages/`, `commands.rs`, `constants.rs`), y WSL vive bajo `platform/wsl/`. Un
archivo de sonda de más de 100 líneas se convierte en una carpeta anidada dentro
de esa sonda con la misma regla recursiva.

Ejemplo actual (`src/info/platform/linux/xpm/`):

```text
src/info/platform/linux/xpm/
├── mod.rs
├── probe.rs
├── scan.rs
├── parallel.rs
├── parse.rs
├── state.rs
├── counts.rs
└── tests/
    ├── mod.rs
    ├── probe.rs
    ├── parallel.rs
    ├── state.rs
    └── fixture.rs
```

### <a id="documentation-layout-target"></a>Disposición de la documentación (objetivo)

La documentación refleja los repositorios de capas y converge progresivamente:

```text
docs/
├── README.md                 índice bilingüe de documentación
├── en/
│   ├── structure.md          mapa de estructura en inglés
│   ├── structure/
│   │   ├── 01-architecture.md
│   │   ├── 02-code-layout.md
│   │   ├── 03-build-and-release.md
│   │   ├── 04-development.md
│   │   └── 05-candidates-and-boundaries.md
│   └── guides/               guías para usuarios y autores (16 archivos)
└── es/
    ├── estructura.md         mapa de estructura en español (espejo)
    ├── structure/            capítulos en español (espejo, mismos nombres de archivo)
    └── guides/               guías en español (espejo)
```

- `docs/README.md` indexa ambos idiomas.
- Las páginas en inglés son la fuente de autoría; las páginas en español las
  reflejan bajo `es/` con los mismos nombres de capítulo y de guía.
- Los capítulos de estructura contienen el modelo, la disposición actual, la
  canalización de compilación y release, el flujo de trabajo de desarrollo y la
  limpieza pendiente. Las guías contienen documentación de tareas para usuarios
  y autores.
- Un hecho, un solo lugar: los capítulos de estructura enlazan a las guías para
  flags, claves de configuración y pasos de tareas; las guías se enlazan entre
  sí por nombre de archivo relativo; no hay Markdown bajo `src/`.
- Las tablas generadas, como las atribuciones de dependencias, se regeneran
  desde su fuente y no se editan a mano.
- La propiedad y los disparadores de actualización de cada grupo de documentos
  están en
  [04 Desarrollo](04-development.md#tests-and-documentation-rules).

## <a id="startup-and-data-flow"></a>Arranque y flujo de datos

1. `main` analiza la CLI (`cli::args`) y llama a `cli::dispatch::run` a través
   de `error::exit_on_error`. `--share` y `--tui` se validan y manejan antes
   del despacho general; `settings::init` configura los flags de tiempo de
   ejecución. Los flags tempranos (`--backup`, `--restore`, `--list-layouts`,
   `--list-modules`, `--clean-cache`) y los flags de mantenimiento
   (`--daemon-stop`, `--daemon-live-stop`, `--gen-config`) se ejecutan antes de
   los subcomandos; sin subcomando, se recurre al fetch predeterminado.
2. El fetch normal carga la configuración: valores predeterminados -> archivo
   de configuración -> tema -> proveedores de configuración -> anulaciones
   (overrides) de la CLI -> hooks `pre_fetch` de las capas.
3. `Info::with_config` ejecuta solo las sondas necesarias para los módulos
   configurados; los contenedores sinf, los paquetes, la IP, los plugins y las
   sondas extendidas se ejecutan de forma concurrente donde son independientes,
   con la caché acotada para paquetes e IP pública.
4. `ui` construye nodos de renderizado a partir de `Info + Config`, renderiza
   layouts/logo, ejecuta hooks `post_render` y efectos/animaciones cuando están
   habilitados, e imprime.
5. Los comandos de complementos resuelven catálogos, prefieren artefactos
   precompilados, recurren al código fuente o a planes de entorno de ejecución
   de invitados, y escriben artefactos y recibos de forma atómica. Los
   artefactos invitados se aceptan y ejecutan solo a través de un proveedor de
   entorno de ejecución declarado por una capa instalada; sin uno, el comando
   falla con un error de instalación que indica cómo resolverlo. Los
   complementos nativos no necesitan una capa.
6. `xfetch --tui` carga la configuración sin procesar, obtiene una vista previa
   del tema y de los cambios de borrador con los efectos secundarios
   deshabilitados, y guarda actualizaciones JSONC precisas de forma atómica. El
   estado de la TUI y la política de vista previa se describen en
   [02 Diseño del código](02-code-layout.md#tui-architecture).
7. Un comando de nivel superior desconocido se resuelve como una capa instalada
   (`xfetch <layer> [args...]`); los subcomandos integrados siempre tienen
   prioridad, y los argumentos posteriores al nombre de la capa se pasan a la
   capa (`src/cli/layer_cmd.rs`).

## <a id="security-boundaries"></a>Fronteras de seguridad

- **Validación del núcleo y seguridad de instalación.** El núcleo valida
  nombres, rutas y URLs de complementos; las instalaciones usan directorios
  temporales aislados y escrituras atómicas; los artefactos precompilados y
  descargados verifican SHA-256 cuando se requiere; los recibos registran los
  artefactos instalados; las llamadas de red y de subproceso están acotadas y
  los tiempos de espera matan el árbol de procesos.
- **Complementos nativos y capas.** Los complementos nativos y las capas
  instaladas se ejecutan sin sandbox con los privilegios del usuario. Trátelos
  como código de confianza.
- **Complementos invitados.** Los artefactos invitados aplican denegación por
  defecto bajo las capacidades y límites del manifiesto que impone su capa de
  entorno de ejecución instalada. El núcleo no interpreta el interior de los
  invitados: delega a través del protocolo genérico de proveedor
  `xfetch-runtime/1` y acepta un artefacto invitado solo cuando un manifiesto
  de capa instalada declara un proveedor `guest_runtime` coincidente.
- **Hooks de capa.** Los hooks `pre_fetch` y `post_render` son opcionales
  (opt-in). Los payloads de los hooks se validan; un hook que falla se informa
  y se omite; el núcleo mantiene como autoritativos los ajustes del usuario
  `layers`, `--no-color`, `--offline` y `--no-cache`.
- **Sin motor incluido.** El núcleo no incluye ningún motor de invitados.
  Instalar una capa de entorno de ejecución es explícito (`xfetch install wasm`
  o `xfetch layer install <name>`).

Consulte [../guides/LAYERS.md](../guides/LAYERS.md) y
[../guides/WASM.md](../guides/WASM.md) para el comportamiento de cara al
usuario. Los detalles de la frontera de confianza de capas y del protocolo de
proveedor están en `xfetch-layers/wasm` (`SECURITY.md`, `README.md`,
`docs/WASM.md`); la propiedad núcleo/capa se detalla en
[05 Candidatos y fronteras](05-candidates-and-boundaries.md#boundaries-core-and-optional-guest-runtime-layers).

## <a id="related-documents"></a>Documentos relacionados

- [../guides/CLI.md](../guides/CLI.md)
- [../guides/CONFIGURATION.md](../guides/CONFIGURATION.md)
- [../guides/PLUGINS.md](../guides/PLUGINS.md),
  [../guides/EFFECTS.md](../guides/EFFECTS.md),
  [../guides/EXTENSIONS.md](../guides/EXTENSIONS.md),
  [../guides/LAYERS.md](../guides/LAYERS.md),
  [../guides/WASM.md](../guides/WASM.md) (referencia a la capa de entorno de ejecución)
- [02 Diseño del código](02-code-layout.md)
- [05 Candidatos y fronteras](05-candidates-and-boundaries.md)
