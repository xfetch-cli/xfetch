# <a id="xfetch-structure"></a>Estructura de xfetch

Este directorio documenta la arquitectura y el modelo de programación del
binario núcleo de `xfetch` (`xfetch-cli/xfetch`). Define dónde pertenece el
código nuevo, mapea el árbol de código fuente actual, registra la canalización
de compilación y release, y hace seguimiento de la limpieza pendiente.

Línea de base actual: edición 2024 de Rust, MSRV 1.98.0, `default = ["update"]`.
Los entornos de ejecución de invitados se instalan como capas externas. El
entorno de ejecución de WebAssembly vive en `xfetch-layers/wasm`; el núcleo
conserva solo la interfaz genérica (seam) `src/addons/runtime/` y no enlaza
ningún motor de invitados.

## <a id="chapters"></a>Capítulos

| Capítulo | Léalo cuando |
| --- | --- |
| [01 Arquitectura](structure/01-architecture.md) | Necesite la constitución arquitectónica, el Modelo de estructura objetivo, el arranque y el flujo de datos, o las fronteras de seguridad |
| [02 Diseño del código](structure/02-code-layout.md) | Necesite el mapa actual de módulos, la estructura de la TUI, el patrón de carpetas de plataforma, la disposición de las pruebas o la disposición de la documentación |
| [03 Compilación y release](structure/03-build-and-release.md) | Necesite las features, las compuertas de CI, los objetivos de release, los instaladores o la regeneración de atribuciones |
| [04 Desarrollo](structure/04-development.md) | Esté agregando un módulo, un comando o una capa de entorno de ejecución de invitados y necesite la lista de verificación, los comandos de verificación o las reglas de documentación |
| [05 Candidatos y fronteras](structure/05-candidates-and-boundaries.md) | Esté saldando deuda, limpiando la estructura o trabajando en las fronteras entre núcleo/capa o entre familias de complementos |

## <a id="guides"></a>Guías

Las guías para usuarios y autores viven en [`guides/`](guides/). El inglés es la
fuente de autoría; el conjunto en español está en `../es/guides/`, y el índice
bilingüe es [`docs/README.md`](../README.md).

- Instalar: [INSTALLATION](guides/INSTALLATION.md),
  [UNINSTALLATION](guides/UNINSTALLATION.md)
- Configurar: [CONFIGURATION](guides/CONFIGURATION.md),
  [GEN_CONFIG](guides/GEN_CONFIG.md),
  [submodules_configuration](guides/submodules_configuration.md),
  [LAYOUTS](guides/LAYOUTS.md), [CUSTOM_X](guides/CUSTOM_X.md),
  [THEMES](guides/THEMES.md), [DAEMON](guides/DAEMON.md)
- Usar: [CLI](guides/CLI.md)
- Extender: [PLUGINS](guides/PLUGINS.md), [EFFECTS](guides/EFFECTS.md),
  [EXTENSIONS](guides/EXTENSIONS.md), [LAYERS](guides/LAYERS.md),
  [WASM](guides/WASM.md)
- Referencia: [ATTRIBUTIONS](guides/ATTRIBUTIONS.md), [BENCHMARKS](guides/BENCHMARKS.md)

## <a id="scope"></a>Alcance

Este mapa cubre el binario núcleo: reglas de arquitectura, disposición del
código fuente, compilación y release, flujo de trabajo de desarrollo y limpieza
pendiente. Las instrucciones de tareas, la referencia de flags y las claves de
configuración pertenecen a las guías y al código; aquí se enlazan, no se copian.
La deuda conocida y los riesgos priorizados están en
[05 Candidatos y fronteras](structure/05-candidates-and-boundaries.md).
