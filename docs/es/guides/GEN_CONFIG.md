<h1>Generación de configuración de xfetch (<code>--gen-config</code>)</h1>

<p>
  <code>xfetch --gen-config</code> genera un archivo de configuración inicial para que pueda ejecutar y
  personalizar xfetch sin escribirlo a mano. Escribe una plantilla lista para usar y, si hay red,
  adjunta el logo ASCII de su sistema operativo/distribución.
</p>

<h2>Uso básico</h2>

<p>
  Genere la configuración en la ubicación predeterminada (<code>~/.config/xfetch/config.jsonc</code> en
  Linux, <code>~/Library/Application Support/xfetch/config.jsonc</code> en macOS,
  <code>%APPDATA%\xfetch\config.jsonc</code> en Windows):
</p>

<pre><code>xfetch --gen-config</code></pre>

<p>Genérela en otra ubicación:</p>

<pre><code>xfetch --gen-config --config ~/my-setup/xfetch-config.jsonc</code></pre>

<h2>Logo de la distribución (<code>--logo</code>)</h2>

<p>
  De forma predeterminada, la configuración generada incluye el logo ASCII del sistema
  operativo/distribución detectado, obtenido del catálogo
  <a href="https://github.com/xfetch-cli/logos">xfetch-cli/logos</a>.
</p>

<h3>Detección automática</h3>

<p>
  La detección lee <code>/etc/os-release</code> (<code>ID</code> + <code>ID_LIKE</code>) en
  Linux y asigna la versión del sistema en macOS (<code>macos-ventura</code>, ...) y Windows
  (<code>windows-11</code>, ...). Orden de resolución: <code>ID</code> exacto → cada
  token de <code>ID_LIKE</code> → logo genérico de la categoría.
</p>

<p>
  El arte obtenido se almacena en <code>&lt;config_dir&gt;/xfetch/logos/&lt;distro-id&gt;.txt</code>
  y la configuración generada lo referencia mediante la clave <code>ascii</code>:
</p>

<pre><code class="language-jsonc">{
    "ascii": "/home/jan/.config/xfetch/logos/ubuntu.txt",
    "layout": "section",
    // ...
}</code></pre>

<h3>Anulación del logo</h3>

<p>
  Elija un logo específico con <code>--logo</code>, anulando el sistema
  operativo/distribución detectado. Sirve cualquier id o alias del catálogo,
  incluidos logos de otros sistemas operativos:
</p>

<pre><code># Máquina Ubuntu, logo de Arch
xfetch --gen-config --logo arch

# Forzar el logo de un sistema/versión específico
xfetch --gen-config --logo windows-11
xfetch --gen-config --logo macos-ventura</code></pre>

<h3>Alternativas</h3>

<ul>
  <li>
    <strong>Id de <code>--logo</code> desconocido:</strong> avisa y usa el logo genérico de la
    categoría actual, guardado como <code>default.txt</code>.
  </li>
  <li>
    <strong>Sin red / error de catálogo / arte no válido:</strong> la plantilla se escribe sin
    logo — el comportamiento anterior. La detección automática recurre a esta alternativa en
    silencio; un <code>--logo</code> explícito imprime una advertencia.
  </li>
  <li>
    <strong>Caché sin conexión:</strong> una vez descargado, el logo permanece en
    <code>&lt;config_dir&gt;/xfetch/logos/</code>, de modo que regenerar más tarde referencia el
    mismo archivo incluso sin internet.
  </li>
</ul>

<p>
  La URL base del catálogo se puede sobrescribir para probar forks o espejos:
</p>

<pre><code>XFETCH_LOGOS_URL=https://raw.githubusercontent.com/&lt;user&gt;/logos/main \
    xfetch --gen-config --logo arch</code></pre>

<h2>Diseño (<code>--layout</code>)</h2>

<p>
  La plantilla incluye el diseño <code>section</code> (módulos agrupados en
  Hardware/Software/Session). Use <code>--layout</code> para generarla con cualquiera de los
  diseños integrados (consulte <a href="LAYOUTS.md">LAYOUTS.md</a>). Ejecute
  <code>xfetch --list-layouts</code> para mostrar todos los nombres aceptados:
</p>

<pre><code>xfetch --gen-config --layout pacman
xfetch --gen-config --layout tree
xfetch --gen-config --layout compact</code></pre>

<p>Nombres de diseño disponibles:</p>

<ul>
  <li><code>default</code>, <code>side-block</code>, <code>tree</code>, <code>section</code>, <code>section-box</code></li>
  <li><code>custom-x</code>, <code>compact</code>, <code>minimal</code></li>
  <li><code>pacman</code>, <code>box</code>, <code>line</code>, <code>dots</code>, <code>bottom_line</code> (variantes clásicas)</li>
  <li><code>horizontal</code>, <code>bottom</code> (diseños verticales)</li>
</ul>

<p>Un nombre de diseño desconocido emite una advertencia y conserva <code>section</code>.</p>

<h2>Ejemplo combinado</h2>

<p>Genere una configuración con el diseño de árbol y el logo de Arch en una máquina Ubuntu:</p>

<pre><code>xfetch --gen-config --layout tree --logo arch --config ~/configs/arch-tree.jsonc</code></pre>

<p>
  Las opciones <code>--logo</code> y <code>--layout</code> solo se aplican a
  <code>--gen-config</code>; el comportamiento en tiempo de ejecución no cambia.
</p>
