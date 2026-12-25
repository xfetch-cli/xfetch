<h1>Efectos</h1>

<p>
  Los <strong>efectos</strong> son animaciones de introducción instalables: cambian la forma en que se
  muestra la información cuando xfetch se inicia. El núcleo renderiza las líneas de los módulos, las entrega a un
  binario de efecto (<code>xfetch-effect-&lt;name&gt;</code>) y reproduce los fotogramas devueltos antes de
  asentarse en el contenido final. Ejemplo: el efecto <code>decrypt</code> revela cada línea
  a partir de glifos mezclados.
</p>

<p>
  Los efectos son <strong>opcionales (opt-in)</strong>: sin el binario instalado, xfetch se renderiza con normalidad.
</p>

<h2>Instalación</h2>

<p>Desde el repositorio de efectos (predeterminado: <a href="https://github.com/xfetch-cli/effects">xfetch-cli/effects</a>):</p>

<pre><code class="language-bash">xfetch effects install decrypt</code></pre>

<p>O desde una ruta local:</p>

<pre><code class="language-bash">xfetch effects install ./effects/decrypt</code></pre>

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
  Las instalaciones y actualizaciones escriben un recibo <code>.install.json</code> junto al
  efecto y conservan el artefacto anterior como <code>.bak</code> para la reversión (rollback).
  Las actualizaciones prefieren el artefacto precompilado; <code>update --source</code> vuelve a compilar
  desde el código fuente registrado.
</p>

<p>
  Las mismas acciones están disponibles mediante la forma unificada
  <code>xfetch addon effect &lt;action&gt;</code>. Consulte
  <a href="CLI.md">CLI.md</a> para la referencia completa de comandos y JSON.
</p>

<p>Administre los efectos instalados:</p>

<pre><code class="language-bash">xfetch effects list
xfetch effects list --verbose
xfetch effects info decrypt
xfetch effects search &lt;query&gt;
xfetch effects available
xfetch effects update decrypt
xfetch effects update --all
xfetch effects update --all --check
xfetch effects rollback decrypt
xfetch effects remove decrypt</code></pre>

<p>
  <code>search</code> lee el catálogo de efectos (<code>index.json</code>),
  filtra por nombre, descripción o entorno de ejecución e imprime el comando de
  instalación correspondiente. <code>available</code> lista todo el catálogo, <code>--json</code>
  emite JSON y <code>XFETCH_EFFECT_INDEX</code> sobrescribe la URL del catálogo.
</p>

<p>
  Tras una instalación correcta, xfetch imprime la entrada <code>"effects"</code> de la
  configuración, las capacidades declaradas y los límites del manifiesto (manifest).
  <code>list --verbose</code> añade el tipo de manifiesto, el entorno de ejecución, la versión y
  si el efecto está habilitado; <code>info</code> imprime los detalles de un
  efecto. Los archivos wasm directos y las URL aceptan <code>--name</code> y
  <code>--manifest</code>; las instalaciones desde directorio y repositorio usan su propio
  nombre y manifiesto.
</p>

<p>Los binarios se almacenan en <code>~/.config/xfetch/effects/</code>. Use
<code>--repo &lt;url&gt;</code> (o la variable de entorno <code>XFETCH_EFFECT_REPO</code>) para instalar
desde un fork o un espejo (mirror).</p>

<h2>Efectos de WebAssembly</h2>

<p>
  Los efectos se pueden compilar a WebAssembly e instalar exactamente igual que los
  nativos. El núcleo detecta el encabezado del binario y ejecuta al invitado en el sandbox,
  aplicando los límites del manifiesto mediante las épocas de wasmtime. Entre los ejemplos hay un
  módulo central en Rust (<code>wasm-matrix</code>) y un componente de Python
  (<code>wasm-python-pulse</code>).
</p>

<pre><code class="language-bash">xfetch effects install ./effects/wasm-matrix
xfetch effects install ./effects/wasm-python-pulse</code></pre>

<p>
  Los efectos producen fotogramas en stdout como cualquier otro plugin, por lo que se aplican las mismas reglas
  de manifiesto y de llamadas al host. Consulte <a href="WASM.md">WASM.md</a>.
</p>

<p>
  Fije un efecto con <code>--sha256 &lt;64-hex-digest&gt;</code> desde un canal
  independiente del artefacto; el digest se exige en las instalaciones wasm descargadas,
  incluidas en el repositorio, compiladas y desde archivo directo. El campo
  <code>sha256</code> del manifiesto también se comprueba, pero solo garantiza la integridad porque
  comparte el origen del artefacto. Una discrepancia aborta la instalación; se rechaza una descarga
  no fijada.
</p>

<p>
  Los efectos nativos se ejecutan como procesos ordinarios, <strong>sin sandbox</strong>, con
  los privilegios de su usuario; solo los efectos wasm usan el sandbox de wasmtime.
</p>

<h2>Configuración</h2>

<pre><code class="language-jsonc">{
    "effects": [
        { "plugin": "glitch", "duration_ms": 700, "fps": 30 },
        { "plugin": "decrypt", "duration_ms": 1500, "fps": 30 }
    ]
}</code></pre>

<p>
  El valor de <code>effects</code> acepta un <strong>objeto único o una lista</strong>; una lista
  reproduce los efectos en secuencia. Cada efecto recibe las mismas líneas renderizadas y se asienta
  en ellas, por lo que encadenar glitch → decrypt fluye sin problemas hacia el fetch final.
</p>

<table>
  <thead>
    <tr><th>Campo</th><th>Tipo</th><th>Predeterminado</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr><td><code>plugin</code></td><td>string</td><td>—</td><td>Nombre del efecto (binario <code>xfetch-effect-&lt;name&gt;</code>).</td></tr>
    <tr><td><code>style</code></td><td>string</td><td>ninguno</td><td>Selector de estilo específico del efecto, que se pasa al efecto.</td></tr>
    <tr><td><code>duration_ms</code></td><td>number</td><td>valor predeterminado del efecto</td><td>Duración total de la animación en milisegundos.</td></tr>
    <tr><td><code>fps</code></td><td>number</td><td>valor predeterminado del efecto</td><td>Fotogramas por segundo.</td></tr>
    <tr><td><code>args</code></td><td>object</td><td>ninguno</td><td>Parámetros de forma libre que se pasan al efecto.</td></tr>
    <tr><td><code>timeout_secs</code></td><td>number</td><td>30</td><td>Red de seguridad: finaliza el proceso del efecto si se ejecuta durante más tiempo. Si no se establece, se usa el valor predeterminado de 30 s; <code>0</code> desactiva el límite.</td></tr>
  </tbody>
</table>

<h2>Cómo escribir un efecto</h2>

<p>
  Los efectos utilizan el protocolo <code>xfetch-effect-api</code> (consulte
  <a href="https://github.com/xfetch-cli/api">xfetch-cli/api</a>): leen un
  <code>EffectRequest</code> desde stdin (las líneas renderizadas más
  <code>style</code>/<code>duration_ms</code>/<code>fps</code>/<code>args</code>) y escriben un
  <code>EffectResponse</code> con una lista no vacía de fotogramas <code>{ delay_ms, lines }</code>.
  El último fotograma debe alcanzar el contenido final.
</p>

<p>
  Las implementaciones de efectos viven en <a href="https://github.com/xfetch-cli/effects">xfetch-cli/effects</a>
  (un crate por efecto, binario <code>xfetch-effect-&lt;name&gt;</code>).
</p>
