<h1>Extensiones</h1>

<p>
  Las extensiones se integran en el ciclo de vida de xfetch en el <strong>momento de carga de la configuración</strong>: reciben
  la configuración totalmente resuelta por stdin y devuelven una versión modificada por
  stdout. Pueden cambiar diseños (layouts), módulos, colores, iconos, logotipos o cargar un archivo de
  configuración completamente distinto.
</p>

<p>
  A diferencia de los plugins (que proporcionan líneas de información o animan logotipos), las extensiones operan sobre la
  propia configuración antes de que se produzca el renderizado.
</p>

<h2>Instalación</h2>

<pre><code class="language-bash">xfetch extension install &lt;name&gt;</code></pre>

<p>O instale desde una ruta local o un repositorio:</p>

<pre><code class="language-bash">xfetch extension install /path/to/xfetch-extension-name
xfetch extension install my-extension --repo https://github.com/user/extensions.git</code></pre>

<p>
  Las instalaciones por nombre remoto descargan el artefacto precompilado publicado (la
  <code>artifact_url</code> wasm o la entrada por target de <code>xfetch-artifacts.json</code>),
  por lo que no se necesita una cadena de herramientas de Rust. Use <code>--prebuilt</code> para exigir
  un artefacto publicado, y <code>--source</code> para compilar desde el código fuente en su lugar.
</p>

<p>
  <code>install --all</code> continúa cuando un complemento (addon) falla e imprime una lista final
  de complementos instalados, ya instalados y no instalados, tanto para las instalaciones
  precompiladas como para las realizadas con <code>--source</code>.
</p>

<p>
  Las instalaciones y actualizaciones escriben un recibo <code>.install.json</code> junto a la
  extensión y conservan el artefacto anterior como <code>.bak</code> para la reversión (rollback).
  Las actualizaciones prefieren el artefacto precompilado; <code>update --source</code> vuelve a compilar
  desde el código fuente registrado.
</p>

<p>
  Las mismas acciones están disponibles mediante la forma unificada
  <code>xfetch addon extension &lt;action&gt;</code>. Consulte
  <a href="CLI.md">CLI.md</a> para la referencia completa de comandos y JSON.
</p>

<p>Liste, inspeccione y elimine las extensiones instaladas:</p>

<pre><code class="language-bash">xfetch extension list
xfetch extension list --verbose
xfetch extension info &lt;name&gt;
xfetch extension search &lt;query&gt;
xfetch extension available
xfetch extension update &lt;name&gt;
xfetch extension update --all
xfetch extension update --all --check
xfetch extension rollback &lt;name&gt;
xfetch extension remove &lt;name&gt;</code></pre>

<p>
  <code>search</code> lee el catálogo de extensiones (<code>index.json</code>),
  filtra por nombre, descripción o entorno de ejecución e imprime el comando de
  instalación correspondiente. <code>available</code> lista todo el catálogo, <code>--json</code>
  emite JSON y <code>XFETCH_EXTENSION_INDEX</code> sobrescribe la URL del catálogo.
</p>

<p>
  Tras una instalación correcta, xfetch imprime la entrada
  <code>"config_providers"</code>, las capacidades declaradas y los
  límites del manifiesto (manifest). <code>list --verbose</code> añade el tipo de manifiesto, el entorno de ejecución,
  la versión y si la extensión está habilitada; <code>info</code> imprime los
  detalles de una extensión. Los archivos wasm directos y las URL aceptan
  <code>--name</code> y <code>--manifest</code>; las instalaciones desde directorio y repositorio
  usan su propio nombre y manifiesto.
</p>

<p>Los binarios instalados residen en <code>~/.config/xfetch/extensions/</code> y se denominan
<code>xfetch-extension-&lt;name&gt;</code> (<code>.exe</code> en Windows).</p>

<h2>Extensiones de WebAssembly</h2>

<p>
  Las extensiones pueden ser artefactos de WebAssembly: el núcleo detecta el encabezado, ejecuta
  al invitado en el sandbox y le entrega el JSON de la configuración resuelta. Las capacidades
  (por ejemplo, leer un directorio de configuración de la lista blanca) provienen del manifiesto,
  y los límites los aplica el entorno de ejecución.
</p>

<pre><code class="language-bash">xfetch extension install ./extensions/wasm-night-mode
xfetch extension install ./extensions/wasm-updates-footer</code></pre>

<p>
  Consulte <a href="WASM.md">WASM.md</a> para ver el esquema del manifiesto, las llamadas al host y
  los ejemplos.
</p>

<p>
  Fije una extensión con <code>--sha256 &lt;64-hex-digest&gt;</code> desde un
  canal independiente del artefacto; el digest se exige en las instalaciones wasm descargadas,
  incluidas en el repositorio, compiladas y desde archivo directo. El campo
  <code>sha256</code> del manifiesto también se comprueba, pero solo garantiza la integridad porque
  comparte el origen del artefacto. Una discrepancia aborta la instalación; se rechaza una descarga
  no fijada.
</p>

<p>
  Las extensiones nativas se ejecutan como procesos ordinarios, <strong>sin sandbox</strong>,
  con los privilegios de su usuario; solo las extensiones wasm usan el sandbox de wasmtime.
</p>

<h2>Activación</h2>

<p>
  Las extensiones se habilitan con el campo <code>config_providers</code> de la configuración.
  Se ejecutan en el orden de declaración, después de la fusión del tema:
</p>

<pre><code class="language-jsonc">{
    "config_providers": [
        {
            "extension": "config-roulette",
            "args": {
                "routes": "~/.config/xfetch/routes.json",
                "strategy": "random"
            }
        }
    ]
}</code></pre>

<p>
  Las extensiones declaran su propio presupuesto de ejecución mediante
  <code>xfetch_extension_api::with_timeout</code> (requerido por el estándar
  oficial). Como red de seguridad, el núcleo puede finalizar una extensión tras un
  plazo opcional por extensión:
</p>

<pre><code class="language-jsonc">{
    "config_providers": [
        { "extension": "config-roulette", "timeout_secs": 5 }
    ]
}</code></pre>

<h2>Extensiones disponibles</h2>

<table>
  <thead>
    <tr><th>Extensión</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>layout-override</code></td>
      <td>Sobrescribe el diseño (layout) y/o los módulos en el momento de la carga.</td>
    </tr>
    <tr>
      <td><code>config-roulette</code></td>
      <td>Elige una configuración aleatoria (<code>"random"</code>) o diaria (<code>"daily"</code>) de una lista JSON de rutas: cada invocación puede mostrar un aspecto diferente.</td>
    </tr>
  </tbody>
</table>

<h2>Protocolo</h2>

<p>El núcleo y las extensiones se comunican con JSON por stdin/stdout:</p>

<p><strong>Solicitud</strong></p>

<pre><code class="language-json">{
    "version": 1,
    "kind": "config_provider",
    "config": { ... },
    "args": { ... }
}</code></pre>

<p><strong>Respuesta</strong></p>

<pre><code class="language-json">{
    "config": { ... }
}</code></pre>

<p>
  La extensión recibe la configuración de xfetch totalmente resuelta (valores predeterminados + archivo de
  configuración + tema), modifica los campos que le interesan y devuelve el objeto de configuración
  completo. Los campos no modificados se conservan.
</p>

<p>
  Los errores deben imprimirse en stderr y el proceso debe salir con un estado distinto de cero.
</p>

<h2>Creación</h2>

<p>
  Las extensiones oficiales y la guía de creación se mantienen en el
  repositorio <a href="https://github.com/xfetch-cli/extensions">xfetch-cli/extensions</a>.
  Los tipos compartidos del protocolo de comunicación residen en
  <a href="https://github.com/xfetch-cli/api">xfetch-cli/api</a>.
</p>
