# <a id="05-candidates-and-boundaries"></a>05 Candidatos y fronteras

Este capítulo registra lo que aún queda fuera del
[Modelo de estructura objetivo](01-architecture.md#target-structure-model),
las limpiezas de estructura candidatas, las fronteras entre el núcleo y las
capas opcionales de entorno de ejecución de invitados, las fronteras entre
familias de complementos y los riesgos priorizados. Los candidatos son
propuestas, no rutas existentes; evalúe cada uno contra el modelo antes de crear
módulos.

## <a id="known-debt-to-pay-down"></a>Deuda conocida por saldar

1. **`src/themes/active.rs` llama a `crate::cli::jsonc_edit`.** Usa
   `Segment` y `replace_value_preserving` para reescribir la clave `theme`. La
   edición de JSONC pertenece a la infraestructura compartida, no a `cli`.

2. **`config` depende de `ui`.** `src/config/model/config.rs` importa
   `crate::ui::custom_x::CustomX`, y `src/config/generate.rs` llama a
   `crate::ui::is_known_layout`. La configuración no debe depender de la
   presentación; el registro de layouts y el tipo de datos custom-x pertenecen a
   un módulo neutral.

3. **`src/ui/nodes/tree.rs` importa `crate::info::format`.** Usa
   `format_gpu_list`, `format_packages` y `format_value`. El formateo debería
   trasladarse a presentación o a un módulo compartido de formato de valores.

4. **`src/ui/` mezcla el dibujo con bucles del daemon y de ejecución en vivo.**
   La orquestación del daemon vive en `ui/daemon/`, `ui/live/`,
   `ui/win_daemon/` y `ui/pidfile.rs` junto al renderizado. La orquestación de
   ejecución debería separarse del renderizado puro.

5. **`src/runtime/flags.rs` guarda flags de proceso en un `OnceLock`.** Es un
   global pragmático usado por ayudantes de log, offline y sin color entre
   capas. El código nuevo debería preferir contexto explícito donde se pueda.

6. **El crate es solo de binario.** `src/main.rs` declara los módulos y no hay
   `src/lib.rs`. Una superficie de biblioteca acotada habilitaría pruebas de
   integración y fronteras de visibilidad más estrictas.

7. **Los instaladores de familia repiten partes del flujo de fuente,
   precompilados e invitados.** `plugins/install/`, `effects/install/` y
   `extensions/install/` llevan archivos paralelos `artifact.rs`, `build.rs`,
   `cargo.rs`, `direct.rs`, `remote.rs` y `source.rs` con las mismas
   responsabilidades; `commands/install/` y `layers/install/` ya han divergido.
   Compartir más a través de `src/addons/install/` y `src/addons/prebuilt/`.

8. **Casos límite al editar arreglos JSONC.** `src/cli/jsonc_edit/` conserva
   los comentarios, pero los casos límite de reordenar/agregar y los fallbacks
   anidados inusuales pueden perder formato o reasignar comentarios. Mantenga
   presentes esos límites y agregue pruebas antes de ampliar su uso.

9. **Herramientas obsoletas tras la separación de Wasm.**
   - `scripts/test-cli-sandbox.sh` todavía espera que `build-info` imprima
     `wasm support` y ejercita `xfetch wasm wit|inspect|run` sin instalar la
     capa wasm. `build-info` imprime `guest runtime: layer-provided`, y el
     comando `wasm` proviene de la capa instalada.
   - `install.sh` mantiene la rama de la era Android
     `--no-default-features --features update` y el flag `XFETCH_ANDROID_WASM`
     descrito como soporte wasm. El núcleo no tiene feature wasm y
     `default = ["update"]`, así que ambas rutas seleccionan actualmente el
     mismo conjunto de features.

## <a id="resolved-or-moved-since-the-previous-architecture-revision"></a>Resuelto o movido desde la revisión anterior de la arquitectura

- El motor de Wasm, WIT, el subcomando estático `wasm`, la feature de Cargo
  `wasm` y las dependencias `wasmtime`/Cranelift se eliminaron del núcleo. La
  ejecución del entorno de ejecución de invitados pasa ahora por la interfaz
  genérica `src/addons/runtime/`, y la capa vive en `xfetch-layers/wasm`.
- Se cumple el objetivo de 100 líneas: los 1223 archivos `.rs` están en 100
  líneas o menos, y no hay ninguna excepción registrada.
- Los monolitos grandes se dividieron en carpetas con fachadas delgadas:
  `runtime.rs` ahora es `runtime/`, `ui/daemon.rs` ahora es `ui/daemon/`,
  `ui/nodes.rs` es `ui/nodes/`, `cli/jsonc_edit.rs` es `cli/jsonc_edit/`, y el
  código de familias se divide en `install/`, `manage/` y `run/` o `runner/`.

## <a id="candidate-structure-cleanup"></a>Limpieza de estructura candidata

Estas son direcciones candidatas, ordenadas por impacto estructural. Cada una
debería aterrizar como su propia refactorización sin cambio de comportamiento.

1. **Superficie acotada de `lib.rs`.** Exponer solo el tipo de error, los
   modelos de config/info y contratos seleccionados desde `src/lib.rs`; deje
   `main.rs` como binario delgado. Esto habilita pruebas de integración
   externas y la aplicación de la visibilidad.
2. **Contexto de ejecución explícito.** Reemplazar las lecturas de `OnceLock`
   de `runtime::flags` por un `RuntimeContext` pasado por despacho y servicios;
   mantener los ayudantes de log como envoltorios delgados sobre el contexto
   explícito.
3. **Infraestructura JSONC compartida.** Mover `jsonc_edit` fuera de `cli` a un
   módulo compartido de nivel superior (propuesto `src/jsonc/`) usado por la
   configuración, los temas, la TUI y las herramientas de respaldo.
4. **Frontera de formato de valores.** Introducir un módulo compartido de
   formato de valores (o mover el formateo a `ui`) para que `ui::nodes` ya no
   importe `info::format`.
5. **Propiedad de layouts y custom-x.** Mover el tipo de datos `CustomX` y la
   lista/registro de layouts conocidos fuera de `ui` para que `config` contenga
   datos simples e `ui` los interprete, eliminando la arista `config -> ui`.
6. **Extracción del runtime del daemon.** Mover la orquestación de
   `ui/daemon/`, `ui/live/`, `ui/win_daemon/` y `ui/pidfile.rs` a un módulo de
   ejecución/servicio fuera de `ui` (propuesto `src/daemon/` o similar);
   mantener `ui` solo como renderizado.
7. **Planes de instalación compartidos entre complementos.** Definir planes
   neutrales a la familia en `addons/install/` y `addons/prebuilt/`; las
   familias conservan nombres, descubrimiento, rutas y valores predeterminados
   propios. Empezar por los archivos paralelos
   `artifact`/`build`/`cargo`/`direct`/`remote`/`source` en plugins, effects y
   extensions.
8. **Endurecimiento de la edición de arreglos JSONC.** Agregar pruebas
   enfocadas y ajustar el comportamiento de reordenar, agregar y de los
   fallbacks anidados en `src/cli/jsonc_edit/` antes de que más llamadores
   dependan de él.
9. **Alineación de herramientas.** Corregir la ruta de salida de las
   atribuciones, actualizar el script de sandbox para el comando `wasm` de la
   capa y eliminar o reetiquetar los flags wasm de Android en `install.sh`.

## <a id="boundaries-core-and-optional-guest-runtime-layers"></a>Fronteras: núcleo y capas opcionales de entorno de ejecución de invitados

| El núcleo posee | La capa posee |
| --- | --- |
| Despacho de CLI, config, sondas de info, renderizado, infraestructura de catálogo/precompilados/recibos/informes/actualización de complementos | Motor de ejecución, política y límites de invitados, interpretación de manifiestos, inspección de artefactos, WIT/contratos para invitados, comandos de herramientas del entorno de ejecución |
| Interfaz genérica (seam) externa de tiempo de ejecución `src/addons/runtime/` (descubrimiento de proveedores, protocolo `xfetch-runtime/1`, operaciones) | Binario proveedor que responde operaciones `xfetch-runtime/1` por stdin/stdout |
| Instalación/actualización/eliminación/hooks/runner de capas (`src/layers/`) y despacho externo de subcomandos (`src/cli/layer_cmd.rs`) | Comandos de nivel superior expuestos como `xfetch <layer> ...`, más su propio `xfetch-layer.json`, `index.json`, `xfetch-artifacts.json`, CI, releases y documentación |
| Compatibilidad con nombres históricos de artefactos `.wasm` y recibos | Formatos concretos de invitados, magic bytes, manifiestos y artefactos precompilados |

Contrato y ejemplo actual:

- Un manifiesto de capa declara un bloque `guest_runtime` con `id`, `protocol`
  (`1`), `extensions` y `magic_hex`. `xfetch-layers/wasm/xfetch-layer.json`
  declara `id: "wasm"`, `protocol: 1`, `extensions: ["wasm"]` y
  `magic_hex: "0061736d"`.
- El descubrimiento del núcleo (`src/addons/runtime/provider/`: `manifest.rs`,
  `registry.rs`, `hex.rs`) lee los manifiestos de capas instaladas, coincide
  con bloques `guest_runtime` e ignora los bloques malformados o incompatibles.
- El sobre del proveedor es JSON por stdin/stdout: una solicitud con
  `protocol: "xfetch-runtime/1"`, `operation` y `args`; una respuesta con
  `protocol`, `ok` y `result` o `error`. Operaciones: `detect`, `describe`,
  `execute`, `install_file`, `download_install`, `install_source`,
  `name_from_path`, `prebuilt_resolve`, `prebuilt_install`.
- `xfetch-layers/wasm` es la capa de referencia: capa `wasm`, binario nativo
  `xfetch-layer-wasm`, crate de biblioteca publicable `xfetch-layer-wasm`
  (nombre de biblioteca `xfetch_wasm_runtime`), herramientas
  `xfetch wasm inspect|run|wit`, WIT vendorizado en `wit/xfetch-runtime.wit` y
  su propia documentación (`README.md`, `docs/WASM.md`, `SECURITY.md`). Su
  `xfetch-artifacts.json` empieza con un mapa `artifacts` vacío hasta que una
  release etiquetada complete hashes por objetivo, así que los instaladores
  recurren a compilar desde la fuente hasta entonces.

Reglas:

- No agregar un nombre, formato, dependencia de motor ni feature de Cargo
  concretos al núcleo. La interfaz (seam) del núcleo sigue siendo genérica.
- Cambiar el bloque del manifiesto o el sobre JSON incrementa la versión del
  protocolo y actualiza ambos lados además de las pruebas de protocolo.
- Los artefactos invitados y los nombres/recibos históricos `.wasm` siguen
  siendo compatibles con el proveedor instalado; el núcleo no elimina los
  complementos instalados cuando falta una capa.
- Sin la capa, los complementos nativos siguen funcionando. La instalación y
  ejecución de artefactos invitados fallan con un error accionable que nombra
  el comando de instalación (`xfetch install wasm` /
  `xfetch layer install <name>`).
- Los artefactos de release del núcleo no incluyen ninguna capa; cada
  repositorio de capa posee su compilación, matriz de objetivos, firma,
  entrada de catálogo y documentación.
- El comportamiento de cara al usuario para capas y el entorno de ejecución de
  Wasm se documenta en [../guides/LAYERS.md](../guides/LAYERS.md) y
  [../guides/WASM.md](../guides/WASM.md); la documentación de autoría de capas
  vive en el repositorio de la capa.

## <a id="boundaries-between-addon-families"></a>Fronteras entre familias de complementos

| Familia | Propósito | Entrada / configuración | Código |
| --- | --- | --- | --- |
| Plugins | Agregar líneas de información o animar el logo | configuración `plugins`; invitados `info_provider` y `logo_animation` | `src/plugins/` |
| Efectos | Transformar la salida renderizada | configuración `effects`; efecto de introducción | `src/effects/` |
| Extensiones | Mutar la configuración en tiempo de carga | `config_providers`; solicitud/respuesta de extensión | `src/extensions/` |
| Comandos | Complementos de comandos de CLI | `xfetch run <name> ...` | `src/commands/` |
| Capas | Funcionalidades completas con comandos de nivel superior y hooks opcionales | `xfetch <name> ...`; configuración `layers` con `pre_fetch`/`post_render` | `src/layers/` |

La infraestructura compartida (`src/addons/`) posee:

- el modelo de complementos (`model/`: tipos, entradas, fragmentos),
- la búsqueda/enrutamiento de catálogo (`catalog/`),
- la resolución e instalación de precompilados (`prebuilt/`),
- los ayudantes de instalación directa y de manifiestos (`install/`),
- los recibos (`.install.json`) e informes (`receipt/`, `report/`),
- los flujos de actualización, comprobación, rollback e instalación total (`update/`),
- la interfaz genérica de entorno de ejecución de invitados (`runtime/`).

`src/install_support/` posee el checkout de código fuente, los directorios, los
nombres y la validación; `net/`, `subprocess/`, `atomic_fs/`, `hash/` y
`cache/` son infraestructura compartida.

Reglas:

- Las familias poseen sus constantes, nombres, descubrimiento, rutas, detalles
  de instalación, gestión y código run/runner; no dependen de `cli` ni de `ui`.
- El código compartido de `addons/` no depende de ninguna familia.
- No duplicar lógica de ciclo de vida (catálogo, precompilados, recibos,
  informe, actualización) en una familia; agréguela a `addons/` y llámela.
- La ejecución de invitados siempre pasa por `addons/runtime/`; las familias
  nunca ramifican según un entorno de ejecución de invitados concreto.
- Los hooks de capa se validan y se ejecutan en el orden de la configuración;
  un hook que falla se informa y se omite, y nunca aborta el fetch.

## <a id="prioritized-risks"></a>Riesgos priorizados

1. **Deriva del contrato núcleo/capa.** El bloque de manifiesto del proveedor y
   el protocolo `xfetch-runtime/1` se implementan en dos repositorios con
   suites de pruebas separadas. Un cambio de un solo lado rompe la instalación
   o la ejecución de invitados. Mitigación: versionar el protocolo, mantener
   las pruebas de protocolo en `src/addons/runtime/tests/` y las pruebas de
   extremo a extremo en la capa, y actualizar ambos lados en el mismo cambio.
2. **Deriva de estructura y documentación.** El mapa de módulos, la
   descripción de compilación/release y la lista de deuda quedan obsoletos al
   moverse las carpetas; CI no tiene compilación de documentación, verificación
   de enlaces ni verificación de deriva. Mitigación: actualizar el capítulo de
   estructura propietario en el mismo cambio que el código, tratar el mapa
   `02 Diseño del código` como parte de todo movimiento de módulos y agregar
   una verificación de enlaces/documentación si crece el conjunto de docs.
3. **Herramientas obsoletas tras la separación.** Los flags Android de
   `install.sh`, las expectativas de Wasm del script de sandbox y la ruta de
   salida de las atribuciones pueden engañar a compilaciones y mantenimiento.
   Mitigación: alinear los tres scripts con el modelo de capas y el árbol de
   documentación antes de depender de ellos en una release o compuerta de CI.

## <a id="related-documents"></a>Documentos relacionados

- [01 Arquitectura](01-architecture.md)
- [02 Diseño del código](02-code-layout.md)
- [../guides/LAYERS.md](../guides/LAYERS.md)
- [../guides/WASM.md](../guides/WASM.md)
