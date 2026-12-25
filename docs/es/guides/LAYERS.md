<h1>Capas</h1>

<p>
  Las capas son funcionalidades completas e instalables para xfetch. Una capa puede
  proporcionar uno o más comandos de nivel superior y, cuando se activa, transforma el
  flujo de fetch. Las capas se invocan directamente como <code>xfetch &lt;name&gt; [args...]</code>,
  sin el prefijo <code>run</code> que usan los addons de comandos.
</p>

<p>
  Los subcomandos propios de xfetch siempre tienen prioridad. Las opciones globales
  deben ir antes del nombre de la capa: <code>xfetch --json demo ...</code>. Las
  opciones que van después del nombre de la capa se pasan a la capa.
</p>

<h2>Instalación</h2>

<pre><code class="language-bash">xfetch layer install &lt;name&gt;
xfetch layer install ./layers/my-layer
xfetch layer install ./my-layer
xfetch layer install https://example.com/releases/layer.wasm --sha256 &lt;64-hex-digest&gt;
xfetch layer install my-layer --repo https://github.com/user/layers.git</code></pre>

<p>
  El instalador acepta un nombre de catálogo, un directorio local de capa, un
  ejecutable nativo directo, un archivo wasm directo o una URL. Las fuentes de
  directorio compilan capas nativas con Cargo o instalan un artefacto wasm cuando
  <code>xfetch-layer.json</code> declara uno. Un repositorio de capas puede mantener el
  código fuente en su raíz, de modo que un repositorio puede ser un único paquete
  instalable con varias funcionalidades. Los manifiestos de capas wasm deben usar
  <code>"kind": "layer"</code>. Las capas instaladas viven en
  <code>~/.config/xfetch/layers/</code> como
  <code>xfetch-layer-&lt;name&gt;</code> (o <code>.wasm</code>).
</p>

<p>
  La forma unificada es <code>xfetch addon layer &lt;action&gt;</code>. Todas las acciones
  de gestión de addons están disponibles:
</p>

<pre><code class="language-bash">xfetch layer list
xfetch layer list --verbose
xfetch layer info &lt;name&gt;
xfetch layer search &lt;query&gt;
xfetch layer available
xfetch layer update &lt;name&gt;
xfetch layer update --all
xfetch layer update --all --check
xfetch layer rollback &lt;name&gt;
xfetch layer remove &lt;name&gt;</code></pre>

<p>
  Las capas oficiales se descubren a través del catálogo de enrutamiento central
  <a href="https://github.com/xfetch-layers/catalog">xfetch-layers/catalog</a>.
  Un nombre simple se resuelve en orden de rutas, con
  <code>dev</code> primero: el núcleo lee el <code>index.json</code> de cada categoría
  en orden e instala desde el repositorio de la categoría que coincida. Use
  <code>--repo</code> para omitir el enrutamiento en una instalación.
</p>

<pre><code class="language-bash">xfetch layer install git-context
xfetch layer install git-context --repo https://github.com/xfetch-layers/dev.git
XFETCH_LAYER_INDEX=./index.json xfetch layer install git-context</code></pre>

<p>
  <code>XFETCH_LAYER_REPO</code> es el repositorio de respaldo que se usa cuando el enrutamiento
  no encuentra coincidencia; <code>XFETCH_LAYER_INDEX</code> sustituye el catálogo de enrutamiento
  central por una URL o una ruta local; <code>XFETCH_LAYER_DEV_DIR</code> añade un
  directorio de búsqueda para desarrollo. <code>--offline</code> bloquea las instalaciones
  desde catálogo y remotas.
</p>

<p>
  Las instalaciones desde catálogo y <code>xfetch layer update</code> prefieren un
  artefacto precompilado publicado antes que compilar desde el código fuente. Las capas nativas
  anuncian una URL y un SHA-256 por objetivo en <code>xfetch-artifacts.json</code>; las capas wasm
  anuncian <code>artifact_url</code> y <code>sha256</code> en
  <code>xfetch-layer.json</code>. Ambos archivos se leen del repositorio
  (o de la <code>ref</code> de la entrada del catálogo), y el artefacto se verifica antes de
  la instalación. Use <code>--prebuilt</code> para exigir un artefacto precompilado
  en lugar de recurrir a una compilación desde el código fuente, o <code>--source</code> para
  recompilar desde el código fuente incluso cuando haya un artefacto disponible. La misma
  opción <code>--source</code> se aplica a <code>layer update</code> y a
  <code>install --all</code>.
</p>

<p>
  Cada capa instalada tiene su propia ayuda. <code>xfetch layer install --help</code>
  documenta la superficie de instalación del núcleo; <code>xfetch &lt;layer&gt; --help</code>
  se pasa a la capa.
</p>

<h2>Ejecutar una capa</h2>

<pre><code class="language-bash">xfetch demo
xfetch demo hello
xfetch demo --flag value
xfetch --json demo hello</code></pre>

<p>
  El núcleo envía una solicitud JSON por stdin e imprime la respuesta
  <code>stdout</code>. Las capas nativas también reciben los argumentos del comando como
  argumentos del proceso. Con <code>--json</code>, el núcleo envuelve el resultado como
  <code>{schema_version, layer, args, exit_code, stdout, stderr, render}</code>.
  Un <code>exit_code</code> distinto de cero se propaga como el código de salida de xfetch.
  Los argumentos del comando son UTF-8; el analizador de la CLI rechaza argv que no sean UTF-8.
</p>

<p>
  La respuesta puede pedir al núcleo que renderice la salida mediante el layout y el logo
  configurados:
</p>

<pre><code class="language-json">{
  "exit_code": 0,
  "stdout": "repo: owner/repo\nauthor: owner\n",
  "stderr": "",
  "render": true
}</code></pre>

<h2>Hooks de fetch</h2>

<p>
  Las capas pueden modificar el comportamiento de xfetch mediante dos hooks opcionales que se activan de forma explícita.
  Primero instale una capa y luego inclúyala en <code>layers</code> en la configuración:
</p>

<pre><code class="language-jsonc">{
    "layers": [
        {
            "layer": "demo",
            "hooks": ["pre_fetch", "post_render"],
            "args": { "mode": "compact" },
            "timeout_secs": 10
        }
    ]
}</code></pre>

<ul>
  <li><code>pre_fetch</code> se ejecuta después del tema, los proveedores de configuración y las sobrescrituras de la CLI, y antes de las sondas y del renderizado. La capa recibe la <code>config</code> resuelta y puede devolver una configuración de reemplazo: módulos, layout, colores, etiquetas, formatos, iconos, plugins, efectos, logo, etc.</li>
  <li><code>post_render</code> se ejecuta después de renderizar las líneas de contenido y antes de los efectos de introducción y de la impresión. La capa recibe <code>lines</code> y puede devolver líneas de reemplazo.</li>
</ul>

<p>
  Los hooks se ejecutan en el orden de la configuración. Un hook que falla o devuelve un
  payload no válido se informa en stderr y se omite; nunca aborta el fetch. El núcleo mantiene
  como autoritativas la lista <code>layers</code> del usuario y las opciones
  <code>--no-color</code>, <code>--offline</code> y <code>--no-cache</code>, de modo que
  una capa de pre-fetch no puede reactivar el acceso a la red ni desactivarse a sí misma.
</p>

<p>
  <code>pre_fetch</code> se ejecuta para el fetch normal y sus modos de salida
  (<code>--json</code>, <code>--get</code>, plantillas y modos daemon,
  incluidas las recargas de daemon en vivo). <code>post_render</code> se aplica solo al
  dibujo de texto normal. Ninguno de los dos hooks se ejecuta para <code>--share</code>, la
  vista previa de la TUI ni <code>xfetch run --render</code>.
</p>

<h2>Protocolo</h2>

<p>
  Las capas usan la versión de protocolo <code>1</code> y <code>kind: "layer"</code>.
  Cada operación devuelve un objeto JSON:
</p>

<pre><code class="language-json">{
  "version": 1,
  "kind": "layer",
  "layer": "demo",
  "operation": "command",
  "command": "demo",
  "argv": ["hello"],
  "cwd": "/home/user/project",
  "env": {},
  "args": null,
  "config": null,
  "lines": null,
  "admin": null
}</code></pre>

<pre><code class="language-json">{
  "exit_code": 0,
  "stdout": "hello\n",
  "stderr": "",
  "render": false,
  "config": null,
  "lines": null
}</code></pre>

<p>
  Las operaciones son <code>command</code>, <code>describe</code>,
  <code>pre_fetch</code> y <code>post_render</code>. La operación
  <code>describe</code> devuelve
  <code>{name, version, kind, description, usage, commands, hooks, options}</code>.
  Las capas nativas también pueden leer <code>XFETCH_LAYER</code>,
  <code>XFETCH_LAYER_OPERATION</code>, <code>XFETCH_LAYER_COMMAND</code> y
  <code>XFETCH_VERSION</code>.
</p>

<h2>Capas WebAssembly</h2>

<p>
  Las capas wasm se detectan por su cabecera y se ejecutan bajo la política del manifiesto.
  Las capacidades se deniegan por defecto. Use el mundo <code>layer</code> de
  <code>xfetch:runtime@0.1.0</code> para guests de componentes, o el contrato JSON de
  stdin/stdout para módulos núcleo de <code>wasm32-wasip1</code>. Consulte
  <a href="WASM.md">WASM.md</a> y la API <code>layer-sdk.md</code>.
</p>

<h2>Seguridad</h2>

<ul>
  <li>Las capas nativas se ejecutan sin sandbox y con los privilegios de su usuario; instale solo capas de confianza.</li>
  <li>Las capas wasm se ejecutan en sandbox según las capacidades y los límites de su manifiesto.</li>
  <li>Los comandos están disponibles después de la instalación; los hooks solo se ejecutan cuando se enumeran explícitamente en <code>layers</code>.</li>
  <li>La salida del hook se valida antes de reemplazar la configuración o las líneas renderizadas.</li>
</ul>
