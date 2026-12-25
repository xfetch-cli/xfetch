<h1>Guía de temas</h1>

<p>
  xfetch cuenta con un sistema de temas que separa la apariencia visual (colores, iconos, diseño) de la configuración de módulos, lo que le permite cambiar de aspecto sin tocar la configuración de sus módulos.
</p>

<h2>Arquitectura</h2>

<p>
  Los temas operan en la capa de carga de la configuración, antes de cualquier renderizado o ejecución de plugins. Cuando establece <code>"theme": "berlin"</code> en <code>config.jsonc</code>, xfetch resuelve el archivo de tema, lo analiza y fusiona tres capas:
</p>

<pre><code>config.jsonc (theme: "berlin", modules: [...])
       |
       v
   1. Load default Config (hardcoded defaults)
       |
       v
   2. Load user config.jsonc
       |
       v
   3. Load theme/berlin.jsonc  ← highest priority
       |
       v
   4. Deep-merge: defaults → config.jsonc → theme
       |
       v
   Final Config (used by renderer)
</code></pre>

<h2>Orden de fusión (gana el último)</h2>

<p>A partir de xfetch v0.2.0, el orden de fusión otorga la máxima prioridad al tema:</p>

<table>
  <thead>
    <tr><th>Capa</th><th>Origen</th><th>Contiene</th></tr>
  </thead>
  <tbody>
    <tr><td>1. Valores predeterminados del núcleo</td><td>Codificados de forma fija en <code>config.rs</code></td><td>Iconos, colores, diseño y módulos predeterminados</td></tr>
    <tr><td>2. Configuración del usuario</td><td><code>config.jsonc</code></td><td><code>modules</code>, <code>info_plugins</code>, además de cualquier sobrescritura visual</td></tr>
    <tr><td>3. Archivo de tema</td><td><code>themes/&lt;name&gt;.jsonc</code></td><td><code>colors</code>, <code>logo_color</code>, <code>logo_colors</code>, <code>layout</code>, <code>palette_style</code>, <code>show_colors</code>, <code>header_icons</code>, <code>footer_text</code>, <code>logo_path</code> (no <code>icons</code> — pertenecen a la configuración del usuario). Las claves no visuales, como <code>info_plugins</code> o <code>config_providers</code>, se rechazan al instalar y se ignoran al fusionar.</td></tr>
  </tbody>
</table>

<p>
  Un campo del archivo de tema <strong>siempre prevalece</strong> sobre el mismo campo en <code>config.jsonc</code> o en los valores predeterminados. Esto significa que el tema proporciona el aspecto final, mientras que <code>config.jsonc</code> gestiona la selección de módulos y la configuración de plugins.
</p>

<p>
  <strong>Nota:</strong> En v0.1.x el orden era el inverso (config.jsonc prevalecía sobre el tema). Si está actualizando, es posible que deba mover las sobrescrituras visuales de <code>config.jsonc</code> al archivo de tema si desea que el tema las controle.
</p>

<h3>Detalles de la fusión</h3>

<p>La fusión usa <code>deep_merge()</code>, que funciona clave por clave:</p>

<ul>
  <li><strong>Objetos:</strong> se fusionan de forma recursiva; cada clave se resuelve de forma independiente</li>
  <li><strong>Cadenas, números y booleanos:</strong> la capa superpuesta reemplaza a la base</li>
  <li><strong>Cadenas vacías:</strong> una cadena vacía <em>no</em> sobrescribe una cadena no vacía (evita que los temas borren iconos por accidente)</li>
  <li><strong>Objetos vacíos <code>{}</code>:</strong> no hacen nada; se conservan las claves existentes</li>
</ul>

<h2>Formato del archivo de tema</h2>

<p>Un archivo de tema es un documento JSONC que contiene solo campos visuales:</p>

<pre><code class="language-jsonc">{
    "layout": "section",
    "show_colors": true,
    "palette_style": "circles",
    "logo_color": "Magenta",
    "colors": {
        "os": "Magenta",
        "cpu": "Red",
        "memory": "Yellow",
        "disk": "Cyan",
        "shell": "Green",
        "wm": "Blue"
    }
}
</code></pre>

<p>
  Los temas declaran solo lo que desean cambiar; todo lo demás (iconos,
  módulos, fuentes) proviene de la configuración del usuario y de los valores predeterminados. <strong>Los iconos
  no forman parte de los temas</strong>: son una elección de fuente por usuario, por lo que
  los temas exportados y los del registro nunca incluyen un bloque <code>icons</code>.
  <code>logo_color</code> colorea el logo ASCII (cualquier nombre de color de la lista
  siguiente).
</p>

<h3>Campos admitidos</h3>

<table>
  <thead>
    <tr><th>Campo</th><th>Tipo</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr><td><code>layout</code></td><td><code>string</code> o <code>null</code></td><td>Estilo de diseño: <code>default</code>, <code>pacman</code>, <code>section</code>, <code>section-box</code>, <code>side-block</code>, <code>tree</code>, <code>compact</code>, <code>minimal</code>, <code>horizontal</code>, <code>bottom</code>, <code>box</code>, <code>line</code>, <code>dots</code>, <code>bottom_line</code>, <code>custom-x</code>, <code>right</code></td></tr>
    <tr><td><code>colors</code></td><td><code>object</code></td><td>Mapeo de colores por módulo (etiquetas + iconos). Las claves son nombres de módulo y los valores son nombres de color: <code>Black</code>, <code>Red</code>, <code>Green</code>, <code>Yellow</code>, <code>Blue</code>, <code>Magenta</code>, <code>Cyan</code>, <code>White</code>, <code>Grey</code>/<code>Gray</code> y variantes oscuras. Cualquier clave de módulo funciona, incluidas las entradas <code>plugin:&lt;name&gt;</code>.</td></tr>
    <tr><td><code>logo_color</code></td><td><code>string</code> o <code>null</code></td><td>Color del logo ASCII (cualquier nombre de color de la lista anterior).</td></tr>
    <tr><td><code>logo_colors</code></td><td><code>array</code> o <code>null</code></td><td>Colores del logo por fila: la fila <code>i</code> usa <code>logo_colors[i % len]</code>, ciclando para logos más altos. Tiene prioridad sobre <code>logo_color</code>. Ejemplo: <code>["Red", "Yellow", "Green", "Cyan", "Blue", "Magenta"]</code>.</td></tr>
    <tr><td><code>palette_style</code></td><td><code>string</code> o <code>null</code></td><td>Visualización de la paleta: <code>squares</code>, <code>circles</code>, <code>triangles</code>, <code>lines</code></td></tr>
    <tr><td><code>show_colors</code></td><td><code>boolean</code></td><td>Muestra muestras de color ANSI en línea junto a cada módulo</td></tr>
    <tr><td><code>logo_path</code></td><td><code>string</code> o <code>null</code></td><td>Ruta a un archivo de logo (ASCII, PNG, JPEG)</td></tr>
    <tr><td><code>header_icons</code></td><td><code>array</code> o <code>null</code></td><td>Iconos del borde superior del diseño Pac-Man</td></tr>
    <tr><td><code>footer_text</code></td><td><code>string</code> o <code>null</code></td><td>Texto del borde inferior del diseño Pac-Man</td></tr>
  </tbody>
</table>

<h2>Resolución de temas</h2>

<p>
  Cuando xfetch carga una configuración con <code>"theme": "dracula"</code>, busca en este orden:
</p>

<ol>
  <li><strong>Ruta directa</strong> — Si el valor contiene <code>/</code> o empieza con <code>~</code>, se carga directamente como ruta de archivo</li>
  <li><strong>Directorio de temas</strong> — Busca <code>&lt;name&gt;.jsonc</code> en <code>~/.config/xfetch/themes/</code></li>
</ol>

<p>Si no se encuentra el tema, la configuración se carga sin él (sin error).</p>

<h2>Comandos de la CLI</h2>

<pre><code class="language-bash"># Lista los temas instalados
xfetch theme list

# Activa un tema (escribe el campo "theme" en config.jsonc)
xfetch theme set nord

# Elimina un archivo de tema
xfetch theme remove nord

# Exporta la configuración visual actual como archivo de tema reutilizable
xfetch theme export my-theme

# Aplica un tema a una sola ejecución sin editar la configuración
xfetch --theme nord

# Lista de temas legible por máquina
xfetch --json theme list

# Registro remoto: buscar, inspeccionar, instalar y actualizar
xfetch theme search dark
xfetch theme info nord
xfetch theme install nord
xfetch theme update --all --check
xfetch theme update nord
</code></pre>

<p>
  Todos los comandos de tema aceptan el indicador global <code>--json</code>. Los comandos remotos
  usan el registro en
  <code>https://raw.githubusercontent.com/xfetch-cli/themes/main/index.json</code>
  (se puede sobrescribir con <code>XFETCH_THEME_INDEX</code>) y quedan bloqueados por
  <code>--offline</code>. Los temas instalados conservan un
  archivo complementario (sidecar) <code>.&lt;name&gt;.xfetch-meta.json</code> con la versión y el origen.
  <code>theme update --check</code> sale con código 1 cuando hay una actualización disponible. Consulte
  <a href="CLI.md">CLI.md</a> para conocer las estructuras JSON y los códigos de salida.
</p>

<h3>Comportamiento de la exportación</h3>

<p>
  <code>xfetch theme export &lt;name&gt;</code> captura el estado visual actual en tiempo de ejecución (después de fusionar las tres capas) y lo escribe en <code>~/.config/xfetch/themes/&lt;name&gt;.jsonc</code>. Esto le permite compartir su aspecto sin exponer su lista de módulos ni la configuración de plugins.
</p>

<p>El archivo exportado contiene solo campos visuales: <code>layout</code>, <code>colors</code>, <code>palette_style</code>, <code>header_icons</code>, <code>footer_text</code>, <code>logo_path</code>, <code>logo_color</code>, <code>logo_colors</code> y <code>show_colors</code>. Los iconos nunca se exportan: son una elección de fuente por usuario y se rellenan con los valores predeterminados.</p>

<h2>Estructura de directorios</h2>

<pre><code>~/.config/xfetch/
    config.jsonc            # Módulos, plugins y referencia de tema
    themes/
        berlin.jsonc        # Archivos de tema: colores, diseño
        dracula.jsonc
        nord.jsonc
        catppuccin-mocha.jsonc
        retro-pacman.jsonc
        tree-compact.jsonc
</code></pre>

<h2>Migración desde v0.1.x</h2>

<p>
  En v0.1.x, <code>config.jsonc</code> prevalecía sobre el tema. Si tenía una configuración detallada con colores e iconos explícitos y luego aplicaba un tema, no se producía ningún cambio visible.
</p>

<p>Para migrar a v0.2.0 o posterior:</p>

<ol>
  <li>Exporte su aspecto actual: <code>xfetch theme export my-look</code></li>
  <li>Aplíquelo: <code>xfetch theme set my-look</code></li>
  <li>Elimine los campos visuales (<code>colors</code>, <code>icons</code>, <code>layout</code>, etc.) de <code>config.jsonc</code> para que el tema pueda controlarlos por completo</li>
  <li>Mantenga <code>modules</code> e <code>info_plugins</code> en <code>config.jsonc</code></li>
</ol>

<h2>Buenas prácticas</h2>

<ul>
  <li>Mantenga los campos visuales (colores, iconos, diseño) en los archivos de tema, no en <code>config.jsonc</code></li>
  <li>Mantenga los campos estructurales (módulos, info_plugins) en <code>config.jsonc</code></li>
  <li>Cree un archivo de tema independiente para cada variante visual que desee</li>
  <li>Exporte su configuración actual como punto de partida: <code>xfetch theme export my-base</code></li>
</ul>
