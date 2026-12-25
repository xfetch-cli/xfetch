<h1>Diseños de xfetch</h1>

<p>
  Este documento explica cómo configurar y personalizar los diseños (layouts) en <code>xfetch</code>.
</p>

<h2>Diseños integrados</h2>

<p>Ejecute <code>xfetch --list-layouts</code> para imprimir todos los nombres de diseño aceptados.</p>

<h3>1. Diseño predeterminado (Clásico)</h3>

<p>
  El diseño predeterminado muestra el logo (ASCII o imagen) a la izquierda y los módulos de información del sistema a la derecha.
</p>

<p><strong>Configuración:</strong></p>
<p>
  Para usar este diseño, simplemente omita la clave <code>layout</code> en su configuración o establézcala en <code>null</code>.
</p>

<pre><code class="language-jsonc">{
    "layout": null,
    // ...
}</code></pre>

<h3>2. Diseño de bloques laterales</h3>

<p>
  Un diseño estructurado en el que las claves y los valores se muestran en dos cajas separadas, una al lado de la otra.
</p>

<p><strong>Configuración:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "side-block"
}</code></pre>

<p><strong>Aspecto:</strong></p>

<pre><code>╭──────────╮ ╭──────────────────────╮
│ User     │ │ jan.rex              │
│ Host     │ │ DIO-LAPTOP           │
╰──────────╯ ╰──────────────────────╯</code></pre>

<h3>3. Diseño de árbol</h3>

<p>
  Muestra los módulos en una estructura de árbol jerárquica. Este diseño admite la agrupación de módulos.
</p>

<p><strong>Configuración:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "tree",
    "modules": [
        {
            "type": "group",
            "title": "OS",
            "modules": ["os", "kernel", "packages"]
        },
        {
            "type": "group",
            "title": "PC",
            "modules": ["cpu", "gpu", "memory"]
        }
    ]
}</code></pre>

<p><strong>Aspecto:</strong></p>

<pre><code> OS
├── os Arch Linux
├── kernel 6.6.1
└── packages 1200 (pacman)
  PC
├── cpu AMD Ryzen 9
└── memory 16 GiB</code></pre>

<h3>4. Diseño de secciones</h3>

<p>
  Muestra los módulos en grupos con encabezados de sección claros.
</p>

<p><strong>Configuración:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "section",
    "modules": [
        {
            "type": "group",
            "title": "Hardware",
            "modules": ["cpu", "gpu", "memory"]
        },
        {
            "type": "group",
            "title": "Software",
            "modules": ["os", "shell"]
        }
    ]
}</code></pre>

<p><strong>Aspecto:</strong></p>

<pre><code>────── Hardware ──────
│ cpu: AMD Ryzen 9
│ memory: 16 GiB

────── Software ──────
│ os: Arch Linux</code></pre>

<h3>5. Diseño Pac-Man</h3>

<p>
  Un diseño enmarcado en una caja inspirado en la interfaz del juego Pac-Man.
</p>

<p><strong>Configuración:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "pacman",
    "header_icons": ["ᗧ", "●", "●", "●", "●"], // Iconos para el borde superior
    "footer_text": "GAME OVER"                 // Texto para el borde inferior
}</code></pre>

<h3>6. Diseño de caja</h3>

<p>
  Muestra la información del sistema encerrada en una caja sencilla con esquinas redondeadas.
</p>

<p><strong>Configuración:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "box"
}</code></pre>

<h3>7. Diseño de líneas</h3>

<p>
  Muestra la información del sistema con una línea separadora horizontal después de cada 3 módulos.
</p>

<p><strong>Configuración:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "line"
}</code></pre>

<h3>8. Diseño de puntos</h3>

<p>
  Similar al diseño de líneas, pero usa puntos como separadores.
</p>

<p><strong>Configuración:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "dots"
}</code></pre>

<h3>9. Diseño de línea inferior</h3>

<p>
  Un diseño minimalista que añade una sola línea horizontal al final de la lista de información.
</p>

<p><strong>Configuración:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "bottom_line"
}</code></pre>

<h2>10. Diseño de secciones en caja</h2>

<p>
  Como <code>section</code>, pero cada grupo se dibuja como su propia caja con un
  título integrado en el borde superior. Los grupos anidados se representan como cajas dentro de cajas.
</p>

<p><strong>Configuración:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "section-box",
    "modules": [
        { "type": "group", "title": "Hardware", "modules": ["cpu", "gpu"] },
        { "type": "group", "title": "Software", "modules": ["os", "shell"] }
    ]
}</code></pre>

<p><strong>Aspecto:</strong></p>

<pre><code>╭─ Hardware ────────────╮
│  Apple M4           │
│ 󰍹 Apple M4           │
╰───────────────────────╯

╭─ Software ────────────╮
│  Darwin 26.5.2       │
╰───────────────────────╯</code></pre>

<h2>11. Diseño Custom-X</h2>

<p>
  El diseño más flexible: cada línea de borde es una plantilla literal escrita en
  el objeto de configuración <code>custom_x</code>, con marcadores de posición <code>{fill}</code> y
  <code>{title}</code>, ancho configurable, divisores internos y cajas por módulo. Consulte
  <a href="CUSTOM_X.md">CUSTOM_X.md</a> para ver la referencia
  completa.
</p>

<p><strong>Configuración:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "custom-x",
    "custom_x": {
        "top": "╔═══════ XFETCH ═══════{fill}╗",
        "bottom": "╚══════════════════════{fill}╝",
        "left": "║",
        "right": "║",
        "fill": "═",
        "padding": 1,
        "width": "full",
        "group_title": "╭─── {title} ───{fill}╮"
    },
    "modules": [
        { "type": "group", "title": "Hardware", "modules": ["cpu", "gpu"] }
    ]
}</code></pre>

<h2>12. Diseño compacto</h2>

<p>
  Diseño de icono a valor sin claves por fila: cada módulo se renderiza como
  <code>icon value</code> en una sola línea. Use <code>show_keys</code> o el mapa
  <code>labels</code> en otros diseños cuando necesite recuperar las claves.
</p>

<p><strong>Configuración:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "compact"
}</code></pre>

<p><strong>Aspecto:</strong></p>

<pre><code> Arch Linux x86_64
 6.6.87.2-arch1-1
 16 GiB / 32 GiB (50%)</code></pre>

<h2>13. Diseño minimalista</h2>

<p>
  Salida de texto sin formato, sin logo, bordes ni iconos: una línea <code>key: value</code>
  por módulo (un módulo cuya entrada <code>labels</code> esté vacía imprime solo su valor).
  <code>key_width</code> sigue rellenando las claves para que los valores queden alineados, y
  los títulos de grupo se renderizan como separadores <code>-- Title --</code>.
</p>

<p><strong>Configuración:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "minimal",
    "key_width": 10
}</code></pre>

<p><strong>Aspecto:</strong></p>

<pre><code>os:        Arch Linux x86_64
kernel:    6.6.87.2-arch1-1
memory:    16 GiB / 32 GiB (50%)</code></pre>

<h2>14. Diseño horizontal</h2>

<p>
  Apila el logo encima de la lista de módulos en lugar de colocarlo al lado. El contenido
  se renderiza exactamente igual que en el diseño clásico; solo cambia la ubicación.
</p>

<p><strong>Configuración:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "horizontal"
}</code></pre>

<h2>15. Diseño inferior</h2>

<p>
  Como <code>horizontal</code>, pero el logo se imprime debajo de la lista de módulos
  (útil cuando la terminal desplaza el fetch fuera de la vista).
</p>

<p><strong>Configuración:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "bottom"
}</code></pre>

<h2>16. Diseño a la derecha</h2>

<p>
  Refleja el diseño clásico: la columna de información está a la izquierda y el logo,
  ASCII o imagen, está a la derecha.
</p>

<p><strong>Configuración:</strong></p>

<pre><code class="language-jsonc">{
    "layout": "right",
    "logo_path": "~/.config/xfetch/logo.png",
    "logo_width": 24
}</code></pre>

<h2>Agrupación de módulos</h2>

<p>
  Para los diseños <code>tree</code> y <code>section</code>, puede definir grupos en la lista <code>modules</code>:
</p>

<pre><code class="language-jsonc">"modules": [
    // Módulo simple
    "uptime",
    
    // Grupo
    {
        "type": "group",
        "title": "Group Title",
        "modules": [
            "os",
            "kernel"
            // ¡También puede anidar grupos!
        ]
    }
]</code></pre>

<h2>Módulos disponibles</h2>

<p>
  Ejecute <code>xfetch --list-modules</code> para obtener el registro autoritativo. Las
  claves extendidas son opcionales y pueden devolver <code>N/A</code> cuando la plataforma
  o el hardware no exponen los datos.
</p>

<ul>
  <li><code>os</code>, <code>kernel</code>, <code>hostname</code>/<code>host</code>,
    <code>user</code>, <code>datetime</code>, <code>uptime</code>,
    <code>shell</code>, <code>terminal</code>, <code>wm</code></li>
  <li><code>packages</code> y <code>packages:&lt;manager&gt;</code></li>
  <li><code>cpu</code>, <code>cpu:temp</code>, <code>cpu:power</code>,
    <code>cpu:vendor</code>, <code>cpu:microcode</code>,
    <code>cpu:topology</code>, <code>cpu:caches</code></li>
  <li><code>gpu</code>, <code>memory</code>, <code>swap</code></li>
  <li><code>disk</code>, <code>disk:health</code>, <code>disk:io</code>,
    <code>disk:inodes</code>, <code>disk:partitions</code>,
    <code>disk:devices</code></li>
  <li><code>power_supplies</code>, <code>sensors</code>, <code>firmware</code>,
    <code>memory:hardware</code>, <code>pci</code>, <code>displays</code>,
    <code>battery</code></li>
  <li><code>virtualization</code>, <code>cgroup</code></li>
  <li><code>local_ip</code>, <code>local_ip:v6</code>, <code>public_ip</code>,
    <code>interfaces</code>, <code>interfaces:link</code>,
    <code>neighbors</code>, <code>dns</code>, <code>wifi</code></li>
  <li><code>palette</code>, <code>header</code>, <code>sep</code>,
    <code>plugin:&lt;name&gt;</code> y entradas de grupo</li>
</ul>

<h2>Iconos</h2>

<p>
  Recomendamos usar <a href="https://www.nerdfonts.com/">Nerd Fonts</a> para los iconos y así garantizar que se muestren correctamente. Puede personalizar los iconos en la sección <code>icons</code> de su archivo de configuración.
</p>

<pre><code class="language-jsonc">"icons": {
    "os": "",
    "cpu": "",
    // ...
}</code></pre>
