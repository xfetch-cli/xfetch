# <a id="02-code-layout"></a>02 Diseño del código

Este capítulo mapea el árbol de código fuente actual del núcleo, la estructura
de la TUI, el patrón de carpetas de plataforma, la disposición de las pruebas y
el árbol de documentación. El árbol converge al
[Modelo de estructura objetivo](01-architecture.md#target-structure-model); el
código nuevo sigue el modelo incluso donde un área existente todavía no ha
convergido.

El crate es solo de binario: `src/main.rs` declara los módulos y no hay
`src/lib.rs` (consulte [05 Candidatos y fronteras](05-candidates-and-boundaries.md)).

## <a id="core-module-map"></a>Mapa de módulos del núcleo

```text
src/
├── main.rs                  punto de entrada mínimo: analiza la CLI, llama a cli::run, exit_on_error
├── error.rs                 XFetchError, códigos de salida estables (0-7), exit_on_error
├── runtime/                 flags de todo el proceso (flags.rs, OnceLock), logging, advertencias, captura de salida
├── cli/
│   ├── mod.rs               Context + cableado de módulos
│   ├── dispatch/            run, early, maintenance, commands, operations, packages, catalog, addon_family
│   ├── args/                definiciones clap derive: root/{cli,enums,commands/*}, config, addons, misc, parse/
│   ├── addon_cmd/           manejadores unificados de install/update/manage de complementos (install/, manage/, source.rs, update.rs)
│   ├── backup_cmd/, backup_restore/   respaldo/restauración de configuración, bundles, prune
│   ├── config_cmd/          config get/set/unset/validate/print/edit/reset/backup/prune (text/, value/)
│   ├── doctor/              diagnósticos: checks/{addons,cache,environment,network,terminal}, platform/, report/
│   ├── fetch/               comando de fetch predeterminado y modos de salida (config.rs, run.rs, template.rs)
│   ├── template/            analizador/renderizador de plantillas (parser/, scope.rs, ...)
│   ├── theme_cmd/           comandos de temas (commands/) + cliente de registro remoto (registry/)
│   ├── tui/                 editor interactivo de configuración (ver abajo)
│   ├── jsonc_edit/          analizador JSONC que conserva comentarios (insert/replace/path)
│   ├── output/              ayudantes de salida JSON y texto, JSON_SCHEMA_VERSION = 1
│   ├── share/               filtrado de --share e informe plano
│   ├── modules/             entradas del catálogo de módulos y comando de listado
│   ├── schema_cmd/          salida de JSON Schema (fetch, addon, backup, config, doctor, run, update)
│   ├── overrides/           validación/construcción de anulaciones (overrides) en tiempo de ejecución
│   ├── env_cmd/, paths_cmd.rs, build_info_cmd.rs, completions.rs, settings.rs
│   ├── layer_cmd.rs         subcomando externo de capa instalada (xfetch <layer> ...)
│   ├── run_cmd.rs           xfetch run <command> ...
│   ├── logo_cmd.rs          lista/vista previa del catálogo de logos
│   ├── uninstall_cmd/       autodesinstalación (prompt, remove, run)
│   └── update_cmd/          superficie del comando update (run, rollback, report, unavailable)
├── config/
│   ├── mod.rs               fachada + ayudantes de rutas
│   ├── model/               Config, ModuleConfig, structs de addon/layer/plugin/effect/provider, overrides, defaults
│   ├── load/                análisis JSONC, fusión, tema, proveedores, rutas, modos, caché
│   ├── generate.rs          generación de configuración inicial
│   └── tests/               fields, glyphs, jsonc, layers, overrides, timeouts, support
├── info/
│   ├── mod.rs, types/       modelo Info (model, keys, units)
│   ├── collect/             canalización de sondas, sondas, plugins, snapshot, cache, bench, build, branches, cpu_extras, peripherals/
│   ├── hardware/            cpu, disk, memory, usage
│   ├── software.rs          shell/terminal/escritorio/usuario (despacho por plataforma)
│   ├── system/              info (os/kernel/uptime/host), network, public_ip, wifi
│   ├── extra/               sondas sinf extendidas: cpu/, cgroup/, network/, power/, inventory/, disk, virtualization, sensors
│   ├── format/              fields/ (base, cpu, memory, os, time), value/ (subst, render)
│   └── platform/            linux/, macos/, windows/, shared/, wsl/ + policy.rs, identity.rs
├── ui/
│   ├── mod.rs               fachada de UI y reexportaciones
│   ├── draw/                canalización de renderizado del fetch (run, output, effects, animation, unsupported)
│   ├── nodes/               Info + Config -> árbol RenderNode (tree, value, palette, plugin)
│   ├── layout.rs            despacho de layouts integrados
│   ├── renders/             classic/{render,compact,minimal,variants}, layouts/{section,section_box,side_block,tree}, colors, format
│   ├── custom_x/            motor y renderizador de plantillas custom-x (template.rs, render/)
│   ├── logo/                carga de ASCII/imagen (source/), estilo, impresión, fotogramas
│   ├── image/               ruta de gráficos kitty (kitty/) y ayudantes de transferencia (transfer/)
│   ├── print/               escritor de terminal, frames/ (animación, efectos), output/ (right, stacked, standard), daemon/
│   ├── frames.rs, pidfile.rs, terminal/, x.rs   archivos de fotogramas de animación, archivos de identidad de PID, tamaño de terminal por plataforma, expansión de rutas/ASCII predeterminado
│   ├── public/              puntos de entrada públicos: content, logo, render_plain
│   ├── daemon/              runtime del daemon de logo animado de Unix (cfg(unix))
│   ├── live/                daemon de estadísticas en vivo de Unix (state/, loop/) (cfg(unix))
│   └── win_daemon/          runtime del daemon de Windows (console/, live/, render/) (cfg(windows))
├── addons/                  infraestructura compartida de complementos
│   ├── model/               AddonKind, AddonEntry, snippets
│   ├── catalog/             búsqueda/disponibles del índice remoto + enrutamiento de capas (document, entry, layer, query, render, source)
│   ├── prebuilt/            resolución de xfetch-artifacts.json / artifact_url, índice por objetivo, instalación nativa/precompilada
│   ├── install/             instalaciones directas de invitados/URL, manejo de manifiestos, inferencia de nombres
│   ├── receipt/             recibos .install.json (model, record, store, info)
│   ├── report/              resúmenes y orientación de install/list/info
│   ├── runtime/             interfaz genérica externa de entorno de ejecución de invitados (sin código Wasm)
│   │   ├── provider/        descubrimiento de manifiestos de capas instaladas + coincidencia de guest_runtime (manifest, registry, hex)
│   │   ├── protocol/        invocación del sobre JSON xfetch-runtime/1 (codec, invoke/)
│   │   └── operations/      detect, describe, execute, name, install/{download,file,source}, prebuilt/{external,install,resolve}
│   └── update/              update/check/rollback/install_all + ayudantes de recibos
├── plugins/                 familia: descubrimiento, nombres, rutas, install/, manage.rs, run.rs
├── effects/                 familia: constantes, descubrimiento, nombres, rutas, install/, manage.rs, run.rs
├── extensions/              familia: descubrimiento, nombres, install/, manage.rs, runner/, types.rs
├── commands/                familia: install/, manage/, run/
├── layers/                  familia: install/, manage/, hooks/, runner/
├── update/                  autoactualizador (cfg(feature = "update"))
│   ├── flow/                options, run, rollback, confirm, command, api
│   ├── github/              release/assets/types + client/
│   ├── install/             dispatch, unix.rs + unix/, windows/ (archive, replace), update.rs
│   ├── platform/            unix.rs, unsupported.rs, windows/
│   ├── provenance/          detección de instalación (cargo, unix, windows/)
│   ├── receipt/, signature/ (cosign, temp, verify), cargo.rs, prebuilt.rs, version.rs
├── themes/                  temas: list/set/remove/export/policy
├── logos/                   catálogo de logos: fetch/validación/modelo/distro
├── cache/                   caché JSON en disco (paquetes, IP pública): store, entries, lock, paths, time
├── atomic_fs.rs + atomic_fs/tests/   reemplazo atómico de archivos
├── hash.rs + hash/tests/             ayudantes SHA-256
├── net.rs + net/tests/               ayudantes del cliente HTTP
├── subprocess/              ejecución acotada de procesos (run, timeout, tree, pipe, precheck, inner)
├── install_support/         directorios de origen de instalación, git, nombres, validación
└── templates/               plantilla de configuración incrustada (config.jsonc)
```

## <a id="tui-architecture"></a>Arquitectura de la TUI

La TUI vive en `src/cli/tui/`. Mantiene el estado, el manejo de eventos, los
borradores y una vista previa controlada por política en archivos cortos
agrupados por área de interacción:

```text
src/cli/tui/
├── mod.rs                 superficie de CLI (validación de --tui/--config) + run
├── app/
│   ├── mod.rs             estado de App, bucle de ejecución/eventos
│   ├── model.rs           modelo de datos de App
│   ├── lifecycle.rs       arranque y cierre
│   ├── save.rs            hooks de orquestación de guardado
│   ├── render/            pantalla, título, superposición de ayuda
│   ├── state/             construct, load, context, cursors, theme
│   ├── keys/              dispatch/, confirm.rs, describe.rs, editor/, filter/, modules/, navigation/, toggle/
│   └── menu/              state, rows, palette, palette_view, labels + addons/, filter/, text/
├── fields/                mod.rs, enums.rs, targets/, editor/, draft/, tests/
├── addons/                mod.rs, plugins/, effects/, extensions.rs, layers/, values/, tests/
├── modules/               mod.rs, plan.rs, row.rs, keys.rs, edit/, tree/, tests/
├── preview/               mod.rs, cache.rs, render.rs, logo_lines.rs, policy.rs, signature.rs, compose/, tests/
├── save/                  mod.rs, apply.rs, edit.rs, insert.rs, segments.rs, values.rs, tests/
├── style/                 mod.rs, field.rs, merge.rs, state.rs, tests.rs
├── logo/                  mod.rs, load.rs, raster.rs, style.rs, tests/
├── draw/                  mod.rs, fit.rs, frame.rs, layout.rs, screen.rs, tests.rs
└── platform/              mod.rs, unix.rs, windows.rs, other.rs
```

Reglas de la TUI:

- `App` es el único estado mutable; los manejadores de teclas mutan el estado o
  llaman a fronteras de servicio explícitas.
- `PreviewCache` posee la frontera de sonda/caché en disco. Su política
  deshabilita efectos, proveedores de configuración, animaciones, daemons y
  hooks de capa; solo `preview_addons` puede ejecutar plugins de información.
- Los borradores (`ConfigDraft`, `AddonState`, `ModuleStyleState`, `ModulePlan`)
  evitan escribir valores no tocados; el guardado emite los campos modificados
  y actualiza `base`.
- Los detalles específicos de terminal se quedan en `platform/`.
- `--tui` requiere una terminal interactiva y acepta solo `--tui` más
  `--config`/`-c`.

## <a id="platform-folders"></a>Carpetas de plataforma

`src/info/platform/mod.rs` expone el despacho de plataforma, y cada plataforma
debajo tiene una fachada `mod.rs` delgada. Cada carpeta de plataforma posee una
subcarpeta por dominio de sonda, y cada sonda conserva un `mod.rs` delgado con
archivos hermanos para las responsabilidades que realmente tiene (`probe.rs`,
`parse.rs`, `render.rs`, `tests.rs`). Los ayudantes compartidos viven bajo
`src/info/platform/shared/` (`commands.rs`, `constants.rs`, `gpu/`,
`packages/`); WSL vive bajo `src/info/platform/wsl/`.

Dominios de plataforma actuales:

```text
src/info/platform/
├── mod.rs, policy.rs, identity.rs
├── linux/     battery/, datetime/, gpu/, live/, network/, os_release/, packages/, xpm/
├── macos/     battery/, datetime/, gpu/, live/, network/, packages/, software/, version/
├── windows/   battery/, cpu/, datetime/, gpu/, live/, network/, packages/, process/, shell/, software/, version/
├── shared/    commands.rs, constants.rs, gpu/, packages/
└── wsl/       detect.rs, mod.rs, model.rs, render.rs, tests.rs
```

Ejemplo del patrón `<os>/<probe>/mod.rs` (`src/info/platform/linux/xpm/`):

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

Si un archivo de sonda supera las 100 líneas o mezcla flujos de trabajo, se
convierte en una carpeta con su mismo nombre dentro de la sonda y se aplica la
regla recursiva. Otros bordes de plataforma siguen la misma regla de frontera:
`ui/daemon/` y `ui/live/` son `cfg(unix)`, `ui/win_daemon/` es `cfg(windows)`,
y los detalles específicos de terminal o de SO se quedan en `ui/pidfile.rs`,
`ui/terminal/`, `addons/install/platform/`, `cli/tui/platform/`, `update/platform/`, `update/provenance/`
y `subprocess/`.

## <a id="test-layout"></a>Disposición de las pruebas

- **Las pruebas unitarias viven junto al módulo** en `tests.rs` o en una carpeta
  `tests/`: por ejemplo `config/tests/`, `addons/runtime/tests/`,
  `ui/renders/tests/`, `info/platform/linux/xpm/tests/`. Los fixtures viven
  junto a esas pruebas.
- **Las pruebas de integración del crate viven en `tests/`** en la raíz del
  repositorio:
  - `tests/cli.rs` prueba el binario compilado con directorios `HOME`/`XDG`
    aislados y verifica la salida JSON/texto, los códigos de salida y los flujos
    de configuración, tema, respaldo, complementos, capas y ejecución.
  - `tests/share_mode.rs` cubre el contrato de filtrado de `--share` y el
    informe plano.
  - `tests/help_snapshots.rs` compara la salida de help, list, modules y schema
    con `tests/snapshots/*.txt`, y exige una salida de ayuda solo ASCII, sin
    emojis.
- **Comprobación manual de extremo a extremo:**
  `scripts/test-cli-sandbox.sh [xfetch-binary]` ejecuta una lista de
  verificación del binario de release en un sandbox temporal. No forma parte de
  `cargo test`; consulte [05 Candidatos y fronteras](05-candidates-and-boundaries.md)
  para sus actualizaciones pendientes de la capa Wasm.
- Las pruebas de integración de invitados y capas viven con el repositorio de la
  capa de entorno de ejecución (`xfetch-layers/wasm/tests/`), no en el
  directorio `tests/` del núcleo.

## <a id="documentation-layout"></a>Disposición de la documentación

El árbol en inglés coincide actualmente con el objetivo definido en
[01 Arquitectura](01-architecture.md#documentation-layout-target):

```text
docs/
├── README.md                 índice bilingüe de documentación
├── en/
│   ├── structure.md          mapa de estructura en inglés
│   ├── structure/            este conjunto de capítulos (01-architecture .. 05-candidates-and-boundaries)
│   └── guides/               guías para usuarios y autores (16 archivos)
└── es/
    ├── estructura.md         mapa de estructura en español (espejo)
    ├── structure/            capítulos en español (espejo; mismos nombres de archivo)
    └── guides/               guías en español (espejo)
```

- Los capítulos de estructura son documentación para mantenedores: reglas de
  arquitectura, disposición actual, compilación/release, flujo de trabajo de
  desarrollo y limpieza pendiente.
- Las guías son documentación de tareas: instalación, configuración, CLI,
  complementos, capas de entorno de ejecución y referencias. Las guías se
  enlazan entre sí por nombre de archivo relativo dentro de `guides/`; los
  capítulos de estructura enlazan a las guías como `../guides/<FILE>.md`.
- `docs/README.md` es el único índice; enlaza ambos idiomas.
- Las reglas de edición y actualización están en
  [04 Desarrollo](04-development.md#tests-and-documentation-rules).
