<h1>Plugins</h1>

<p>
  xfetch admite plugins externos que se ejecutan como ejecutables independientes. El binario del núcleo
  descubre un plugin, envía una solicitud JSON por stdin y lee una respuesta JSON por
  stdout. El entorno de ejecución (runtime) permanece en el repositorio del núcleo, mientras que las implementaciones oficiales de los plugins
  viven en el repositorio dedicado <strong>plugins</strong>.
</p>

<h2>Repositorio oficial de plugins</h2>

<p>
  Los plugins oficiales y la guía completa de creación se mantienen en:
</p>

<pre><code>https://github.com/xfetch-cli/plugins</code></pre>

<p>
  Use ese repositorio para el código fuente de los plugins, la documentación específica de cada plugin y las
  pautas de contribución.
</p>

<h2>Modelo de instalación</h2>

<p>
  Los usuarios finales deben instalar los plugins oficiales por nombre desde el repositorio remoto:
</p>

<pre><code class="language-bash">xfetch plugin install animate-logo
xfetch plugin install --all</code></pre>

<p>
  Las instalaciones remotas usan por defecto artefactos precompilados publicados, de modo que una máquina
  nueva no necesita Git ni una cadena de herramientas (toolchain) de Rust. Los plugins Wasm anuncian
  <code>artifact_url</code> y <code>sha256</code> en su manifiesto (manifest); los plugins
  nativos publican una URL y un hash por cada target en
  <code>xfetch-artifacts.json</code>. <code>install --all</code> descarga
  todos los plugins precompilados anunciados por el catálogo y omite los que
  ya están instalados; añada <code>--force</code> para reinstalarlos y
  <code>--source</code> para clonar y compilar desde el código fuente en su lugar.
</p>

<p>
  <code>install --all</code> nunca se interrumpe por un solo complemento (addon): continúa
  y, al final, imprime una lista de complementos instalados, ya instalados y no
  instalados. El mismo resumen se imprime para las instalaciones precompiladas y
  para las realizadas con <code>--source</code>.
</p>

<p>
  Use <code>--prebuilt</code> para exigir un artefacto publicado: la instalación
  falla en lugar de recurrir a una compilación. Sin ninguno de los dos indicadores, un nombre
  del catálogo intenta primero el artefacto precompilado y solo compila cuando no hay
  un artefacto publicado para esta plataforma.
</p>

<p>
  Instale desde un repositorio personalizado con <code>--repo</code> (o <code>-r</code>),
  o apunte el remoto predeterminado a otra ubicación con la
  variable de entorno <code>XFETCH_PLUGIN_REPO</code>. Los repositorios personalizados
  sin artefactos publicados conservan el flujo de compilación desde el código fuente:
</p>

<pre><code class="language-bash">xfetch plugin install my-plugin --repo https://github.com/user/plugins.git
XFETCH_PLUGIN_REPO=https://github.com/user/plugins.git xfetch plugin install my-plugin</code></pre>

<p>
  Las fuentes locales se buscan en el directorio de trabajo, en <code>plugins/</code>
  y en las estructuras anidadas de los repositorios; <code>XFETCH_PLUGIN_DEV_DIR</code> añade
  un directorio de desarrollo adicional a esa ruta de búsqueda.
</p>

<p>
  Cada instalación correcta escribe un recibo <code>.install.json</code> junto al
  plugin. En él se registran la versión, el origen, el repositorio y el hash del artefacto que usa
  <code>update</code>. Las actualizaciones prefieren el artefacto precompilado publicado y
  conservan el binario anterior como <code>.bak</code> para <code>rollback</code>;
  <code>update --source</code> vuelve a compilar desde el código fuente registrado.
</p>

<p>
  Las mismas acciones están disponibles mediante la forma unificada
  <code>xfetch addon plugin &lt;action&gt;</code>. Consulte
  <a href="CLI.md">CLI.md</a> para la referencia completa de comandos y JSON.
</p>

<h2>Administrar plugins instalados</h2>

<pre><code class="language-bash">xfetch plugin list
xfetch plugin list --verbose
xfetch plugin info &lt;name&gt;
xfetch plugin update &lt;name&gt;
xfetch plugin update --all
xfetch plugin update --all --check
xfetch plugin rollback &lt;name&gt;
xfetch plugin search &lt;query&gt;
xfetch plugin available
xfetch plugin remove &lt;name&gt;</code></pre>

<p>
  <code>search</code> lee el catálogo del repositorio (<code>index.json</code>),
  filtra por nombre, descripción, tipo o entorno de ejecución e imprime el comando de instalación
  correspondiente. <code>available</code> es un alias con una consulta vacía y
  <code>--json</code> emite resultados legibles por máquina. Establezca
  <code>XFETCH_PLUGIN_INDEX</code> para usar un archivo local o el catálogo de un fork.
</p>

<p>
  Después de una instalación correcta, xfetch imprime el fragmento de configuración necesario
  para habilitar el plugin, además de las capacidades y los límites declarados.
  <code>list --verbose</code> añade el tipo de manifiesto, el entorno de ejecución, la versión,
  las capacidades y si el plugin está habilitado actualmente. <code>info</code>
  imprime los mismos detalles para un plugin instalado.
</p>

<p>
  Los archivos wasm directos y las URL aceptan <code>--name &lt;name&gt;</code> para
  sobrescribir el nombre instalado y <code>--manifest &lt;file&gt;</code> para
  adjuntar un manifiesto complementario (sidecar). Estas opciones no se aplican a las instalaciones desde directorio o
  desde repositorio, que ya proporcionan su propio nombre y manifiesto.
</p>

<h2>Plugins de WebAssembly</h2>

<p>
  Un plugin puede ser un artefacto WebAssembly en lugar de un ejecutable nativo. El
  núcleo detecta los binarios wasm por su encabezado, los ejecuta en un entorno de ejecución de wasmtime
  aislado (sandbox) y mantiene el mismo protocolo JSON, por lo que la configuración, el listado y
  los tiempos de espera se comportan de forma idéntica. Los plugins Wasm pueden escribirse en Rust, Python,
  Go, C y otros lenguajes que tengan como target <code>wasm32-wasip1</code> o el
  modelo de componentes.
</p>

<pre><code class="language-bash">xfetch plugin install ./plugins/wasm-pacman
xfetch plugin install https://example.com/releases/plugin.wasm
xfetch plugin install https://example.com/releases/plugin.wasm --sha256 &lt;64-hex-digest&gt;
xfetch wasm inspect ~/.config/xfetch/plugins/xfetch-plugin-wasm-pacman.wasm
xfetch wasm run ./plugin.wasm --request '{"version":1,"kind":"info_provider"}'</code></pre>

<p>
  Las capacidades (HTTP, procesos, sistema de archivos, entorno) y los límites se
  declaran en un manifiesto junto al artefacto. Consulte
  <a href="WASM.md">WASM.md</a> para ver la referencia completa y los plugins
  de ejemplo.
</p>

<blockquote>
  <strong>Integridad de los artefactos:</strong> pase <code>--sha256 &lt;hex&gt;</code>
  desde un canal independiente del artefacto (notas de la versión, un anuncio
  firmado, un hash que haya calculado usted mismo) para fijar un plugin. Un
  <code>"sha256"</code> proporcionado por el manifiesto solo garantiza la
  integridad: comparte el origen del artefacto, por lo que detecta corrupción,
  pero no puede proteger frente a un repositorio que cambie tanto el artefacto
  como el manifiesto. Una discrepancia aborta la instalación antes de que se
  escriba nada, y <code>--sha256</code> se exige en todas las rutas de instalación
  wasm (descargada, incluida en el repositorio, compilada y desde archivo directo).
  Las instalaciones desde URL remota requieren un hash: si ni
  <code>--sha256</code> ni el manifiesto lo proporcionan, se rechaza la descarga.
  Los comandos de compilación del manifiesto se ejecutan sin sandbox y piden confirmación; <code>XFETCH_ALLOW_BUILD=1</code> los permite de forma no interactiva.
</blockquote>

<blockquote>
  <strong>Límite del sandbox:</strong> los invitados wasm se ejecutan dentro del
  sandbox de wasmtime con capacidades denegadas por defecto. Los plugins nativos se ejecutan como
  procesos ordinarios, <strong>sin sandbox</strong>, con todos los privilegios
  de su usuario. Instale plugins nativos solo desde fuentes de confianza.
</blockquote>

<blockquote>
  <strong>Tiempos de espera:</strong> los invitados wasm no usan
  los hilos de trabajo (worker threads) de <code>with_timeout</code> (no disponibles en
  <code>wasm32-wasip1</code>); el entorno de ejecución aplica el plazo mediante
  las épocas de wasmtime, usando el valor <code>timeout_ms</code> del manifiesto o
  el valor <code>timeout_secs</code> de la configuración.
</blockquote>

<h2>Configuración</h2>

<p>
  Los plugins se configuran en el archivo de configuración principal. El valor de <code>plugin</code> puede ser un
  nombre corto o una ruta completa a un ejecutable.
</p>

<pre><code class="language-jsonc">{
  "logo_animation": {
    "plugin": "animate-logo",
    "style": "frame",
    "fps": 6,
    "duration_ms": 8000,
    "loop": true,
    "frames_path": "~/.config/xfetch/logos/fox.txt"
  }
}
</code></pre>

<p>
  Para el estilo <code>frame</code>, <code>frames_path</code> puede ser un solo archivo cuyos
  fotogramas estén separados por una línea que contenga <code>===</code>, o un array de archivos (uno
  por fotograma). Otros valores de <code>style</code> incluyen <code>sweep</code> (predeterminado),
  <code>wave</code>, <code>rainbow</code>, <code>sparkle</code>, <code>breathing</code>
  y <code>none</code>.
</p>

<blockquote>
  <strong>Nota:</strong> <code>duration_ms</code> y <code>loop</code> solo se aplican a la
  animación de una sola vez (modo daemon desactivado). Con <code>"daemon": true</code>, la animación
  se repite indefinidamente y estos campos se ignoran. Consulte <a href="DAEMON.md">DAEMON.md</a>.
</blockquote>

<h2>Tiempos de espera</h2>

<p>
  Cada plugin declara su propio presupuesto de ejecución en su código mediante
  <code>xfetch_plugin_api::with_timeout</code>; este es el control principal
  y lo exige el estándar oficial de plugins (su cumplimiento se verifica en CI).
  Los plugins responden con líneas de respaldo cuando se agota el presupuesto, de modo que el núcleo
  siempre recibe una respuesta.
</p>

<p>
  Como red de seguridad para plugins que no cooperan o de terceros, el núcleo finaliza el
  proceso del plugin después de un plazo definido en la configuración (<code>timeout_secs</code>);
  cuando el campo no está definido, el núcleo aplica un valor predeterminado de 30 s, y <code>0</code>
  desactiva el límite por completo.
</p>

<pre><code class="language-jsonc">{
  "info_plugins": [
    { "plugin": "weather", "timeout_secs": 20 }
  ],
  "logo_animation": {
    "plugin": "animate-logo",
    "timeout_secs": 10
  }
}
</code></pre>

<h2>Protocolo</h2>

<p>
  xfetch se comunica con los plugins mediante JSON por stdin/stdout. La solicitud incluye
  el tipo de plugin y los argumentos específicos de cada plugin. La respuesta devuelve
  líneas renderizadas o fotogramas de animación.
</p>

<pre><code class="language-json">{
  "version": 1,
  "kind": "logo_animation",
  "lines": ["__  __", " \\ \\/ /"],
  "args": {
    "fps": 12,
    "duration_ms": 1200,
    "loop": false
  }
}
</code></pre>

<pre><code class="language-json">{
  "frames": [
    {
      "delay_ms": 80,
      "lines": ["__  __", " \\ \\/ /"]
    }
  ]
}
</code></pre>

<h2>Catálogo y documentación de plugins</h2>

<p>
  Todos los plugins oficiales, su documentación y la guía de desarrollo se mantienen en el
  repositorio <a href="https://github.com/xfetch-cli/plugins">xfetch-cli/plugins</a>:
</p>

<ul>
  <li>Catálogo y referencia de plugins: <a href="https://github.com/xfetch-cli/plugins">github.com/xfetch-cli/plugins</a></li>
  <li>Guía de desarrollo de plugins: <a href="https://github.com/xfetch-cli/plugins/blob/main/docs/README.md">docs/README.md</a></li>
  <li>Crate compartido de la API de plugins: <a href="https://github.com/xfetch-cli/api">github.com/xfetch-cli/api</a></li>
</ul>

<h2>Licencias de plugins</h2>

<p>
  Los plugins propios de xfetch están licenciados bajo GPL-3.0-only. Los plugins que no
  son obra de xscriptor pueden usar sus propias licencias conforme a la excepción para
  complementos (addons) de la <a href="https://github.com/xfetch-cli/xfetch/blob/main/LICENSE">LICENSE del núcleo</a>.
  Se recomienda una licencia compatible con GPL-3.0-only.
</p>
