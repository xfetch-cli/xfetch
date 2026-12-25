<h1>Guía de configuración</h1>

<p>
  <strong>xfetch</strong> es muy personalizable mediante archivos JSONC (JSON con comentarios). Esta guía explica cómo personalizar cada aspecto de la herramienta.
</p>

<h2>Ubicación del archivo de configuración</h2>

<p>
  De forma predeterminada, xfetch busca un archivo de configuración en:
</p>

<ul>
  <li><strong>Linux</strong>: <code>~/.config/xfetch/config.jsonc</code></li>
  <li><strong>Windows</strong>: <code>%APPDATA%\xfetch\config.jsonc</code></li>
  <li><strong>macOS</strong>: <code>~/Library/Application Support/xfetch/config.jsonc</code></li>
</ul>

<p>
  También puede pasar un archivo de configuración personalizado con la opción <code>--config</code>:
</p>

<pre><code class="language-bash">xfetch --config path/to/my_config.jsonc</code></pre>

<p>
  Los ajustes predefinidos curados y los ejemplos orientados a plugins se mantienen por separado en
  <a href="https://github.com/xfetch-cli/configs">xfetch-cli/configs</a>.
</p>

<h2>Opciones de línea de comandos</h2>

<p>
  Esta tabla es un resumen. La referencia completa, incluidos los modos de salida, los esquemas
  JSON, las anulaciones en tiempo de ejecución y los códigos de salida, está en
  <a href="CLI.md">CLI.md</a>.
</p>

<table>
  <thead>
    <tr><th>Opción / Comando</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr><td><code>xfetch</code></td><td>Renderiza el fetch con el diseño predeterminado (o configurado).</td></tr>
    <tr><td><code>xfetch --config &lt;path&gt;</code></td><td>Usa un archivo de configuración personalizado.</td></tr>
    <tr><td><code>xfetch --daemon</code></td><td>Se ejecuta en modo daemon: fija un fetch animado en la parte superior de la terminal y mantiene el prompt utilizable debajo. Consulte <a href="DAEMON.md">DAEMON.md</a>.</td></tr>
    <tr><td><code>xfetch --daemon-stop</code></td><td>Detiene el daemon en ejecución.</td></tr>
    <tr><td><code>xfetch --no-daemon-live</code></td><td>Desactiva el daemon de estadísticas en vivo (<code>daemon_live</code>) aunque esté habilitado en la configuración.</td></tr>
    <tr><td><code>xfetch --daemon-live-stop</code></td><td>Detiene el daemon de estadísticas en vivo en ejecución.</td></tr>
    <tr><td><code>xfetch --daemon-live-reload</code></td><td>Fuerza la recarga en caliente en el daemon de estadísticas en vivo (equivale a <code>"daemon_live_reload": true</code>).</td></tr>
    <tr><td><code>xfetch --gen-config</code></td><td>Genera una configuración inicial en la ubicación predeterminada. Consulte <a href="GEN_CONFIG.md">GEN_CONFIG.md</a>.</td></tr>
    <tr><td><code>xfetch --list-layouts</code></td><td>Muestra los nombres de diseño aceptados por <code>--layout</code>.</td></tr>
    <tr><td><code>xfetch --layout &lt;name&gt;</code></td><td>Sustituye el diseño para esta ejecución. Con <code>--gen-config</code>, selecciona el diseño generado.</td></tr>
    <tr><td><code>xfetch --theme &lt;name&gt;</code></td><td>Sustituye el tema activo para esta ejecución.</td></tr>
    <tr><td><code>xfetch --modules &lt;list&gt;</code>, <code>--only &lt;list&gt;</code></td><td>Sustituye la lista de módulos renderizados por una lista de claves separadas por comas.</td></tr>
    <tr><td><code>xfetch --json</code></td><td>Emite JSON legible por máquina con <code>schema_version: 1</code>.</td></tr>
    <tr><td><code>xfetch --get &lt;key&gt;</code></td><td>Muestra solo las claves de módulo solicitadas. Repita la opción o use comas.</td></tr>
    <tr><td><code>xfetch --template &lt;file&gt;</code>, <code>--format &lt;string&gt;</code></td><td>Renderiza el fetch con una plantilla que usa marcadores <code>{{key}}</code>.</td></tr>
    <tr><td><code>xfetch --color auto|always|never</code>, <code>--no-color</code></td><td>Controla la salida ANSI. Las imágenes no se ven afectadas.</td></tr>
    <tr><td><code>xfetch --offline</code></td><td>Desactiva la IP pública, los catálogos, la comprobación de actualizaciones y la obtención del logo.</td></tr>
    <tr><td><code>xfetch --no-cache</code></td><td>Omite la caché de paquetes y de IP pública durante esta ejecución.</td></tr>
    <tr><td><code>xfetch --quiet</code>, <code>--verbose</code></td><td>Suprime la salida informativa o imprime diagnósticos adicionales.</td></tr>
    <tr><td><code>xfetch --log-level &lt;level&gt;</code></td><td>Nivel de registro: off, error, warn, info, debug o trace.</td></tr>
    <tr><td><code>xfetch --log-json</code></td><td>Emite los registros como líneas JSON en stderr.</td></tr>
    <tr><td><code>xfetch --list-modules</code></td><td>Muestra las claves de módulo aceptadas en <code>modules</code>.</td></tr>
    <tr><td><code>xfetch doctor [--network] [--fix] [--bench] [--image]</code></td><td>Diagnostica el binario, la configuración, la terminal, el protocolo de imágenes, los complementos y la caché. <code>--fix</code> aplica correcciones seguras; <code>--bench</code> añade tiempos de sondeo; <code>--image</code> muestra una vista previa del logo en una TTY.</td></tr>
    <tr><td><code>xfetch modules</code></td><td>Lista el registro de módulos (igual que <code>--list-modules</code>).</td></tr>
    <tr><td><code>xfetch config validate|print|get|set|unset|reset|edit|backups|prune|backup|restore</code></td><td>Valida, imprime, lee, edita, respalda o restaura la configuración. Consulte <a href="CLI.md">CLI.md</a>.</td></tr>
    <tr><td><code>xfetch completions &lt;shell&gt;</code></td><td>Genera el autocompletado del shell (bash, zsh, fish, elvish, powershell).</td></tr>
    <tr><td><code>xfetch man [--output &lt;path&gt;]</code></td><td>Renderiza la página de manual (man).</td></tr>
    <tr><td><code>xfetch addon &lt;kind&gt; &lt;action&gt;</code></td><td>Comando unificado de complementos (addons) para plugins, efectos, extensiones, comandos y capas.</td></tr>
    <tr><td><code>xfetch command install|list|info|search|update|rollback|remove</code></td><td>Gestiona los complementos de comandos de la CLI. Consulte <a href="CLI.md">CLI.md</a>.</td></tr>
    <tr><td><code>xfetch run &lt;name&gt; [--] &lt;args&gt;</code></td><td>Ejecuta un complemento de comando instalado; <code>--render</code> usa el diseño principal.</td></tr>
    <tr><td><code>xfetch theme search|info|install|update|list|set|remove|export</code></td><td>Gestiona temas locales y remotos. Consulte <a href="THEMES.md">THEMES.md</a> y <a href="CLI.md">CLI.md</a>.</td></tr>
    <tr><td><code>xfetch logo list|preview</code></td><td>Explora y previsualiza el catálogo de logos ASCII.</td></tr>
    <tr><td><code>xfetch schema [kind]</code></td><td>Muestra documentos JSON Schema para las salidas legibles por máquina.</td></tr>
    <tr><td><code>xfetch paths</code></td><td>Muestra las rutas resueltas de configuración, complementos, caché, respaldos y datos.</td></tr>
    <tr><td><code>xfetch env</code></td><td>Muestra el contexto de compilación, plataforma, entorno, ajustes y rutas.</td></tr>
    <tr><td><code>xfetch build-info</code></td><td>Muestra la versión, el objetivo, el perfil y las características habilitadas.</td></tr>
    <tr><td><code>xfetch self-uninstall [--purge]</code></td><td>Elimina el binario y, opcionalmente, la configuración, la caché y los datos.</td></tr>

    <tr><td><code>xfetch --clean-cache</code></td><td>Vacía la caché de módulos.</td></tr>
    <tr><td><code>xfetch --backup</code></td><td>Respalda la configuración que está en uso, incluidos su tema y las rutas de config-roulette.</td></tr>
    <tr><td><code>xfetch --restore</code></td><td>Restaura el respaldo de configuración más reciente.</td></tr>
    <tr><td><code>xfetch --benchmark</code></td><td>Muestra información de benchmarking para el paso de recopilación de información.</td></tr>
    <tr><td><code>xfetch plugin install|list|update|rollback|remove &lt;name&gt;</code></td><td>Gestiona plugins, incluidos <code>install --all</code> y <code>update --all</code>. Consulte <a href="PLUGINS.md">PLUGINS.md</a>.</td></tr>
    <tr><td><code>xfetch extension install|list|update|rollback|remove &lt;name&gt;</code></td><td>Gestiona extensiones, incluidas <code>install --all</code> y <code>update --all</code>. Consulte <a href="EXTENSIONS.md">EXTENSIONS.md</a>.</td></tr>
    <tr><td><code>xfetch theme list|set|remove|export &lt;name&gt;</code></td><td>Gestiona temas. Consulte <a href="THEMES.md">THEMES.md</a>.</td></tr>
    <tr><td><code>xfetch effects install|list|update|rollback|remove &lt;name&gt;</code></td><td>Gestiona efectos de introducción, incluidos <code>install --all</code> y <code>update --all</code>. Consulte <a href="EFFECTS.md">EFFECTS.md</a>.</td></tr>
    <tr><td><code>xfetch wasm inspect|run|wit</code></td><td>Herramientas para invitados de WebAssembly. Consulte <a href="WASM.md">WASM.md</a>.</td></tr>
    <tr><td><code>xfetch update [--check] [--prebuilt] [--bin-dir &lt;dir&gt;] [--yes] [--rollback]</code></td><td>Comprueba si hay una versión más reciente y la instala cuando se reconoce el método de instalación, o revierte al binario anterior. Consulte <a href="INSTALLATION.md">INSTALLATION.md</a>.</td></tr>
  </tbody>
</table>

<h2>Temas</h2>

<p>
  xfetch dispone de un sistema de temas que permite cambiar los estilos visuales (colores, iconos, diseño) de forma independiente de la configuración de sus módulos.
</p>

<p>
  Establezca el tema activo en su configuración con el campo <code>theme</code>:
</p>

<pre><code class="language-jsonc">{
    &quot;theme&quot;: &quot;berlin&quot;,
    &quot;modules&quot;: [&quot;os&quot;, &quot;kernel&quot;, &quot;memory&quot;]
}</code></pre>

<p>
  Los archivos de tema se encuentran en <code>~/.config/xfetch/themes/&lt;name&gt;.jsonc</code> y contienen solo campos visuales (colores, iconos, diseño). El tema se fusiona con su configuración y tiene la máxima prioridad.
</p>

<p>Consulte <a href="THEMES.md">THEMES.md</a> para ver la referencia completa del sistema de temas.</p>

<h2>Estructura básica</h2>

<p>
  Una configuración mínima tiene este aspecto:
</p>

<pre><code class="language-jsonc">{
    &quot;modules&quot;: [&quot;os&quot;, &quot;kernel&quot;, &quot;memory&quot;],
    &quot;show_colors&quot;: true
}</code></pre>

<h2>Personalización de módulos</h2>

<p>
  El array (arreglo) <code>modules</code> determina qué información se muestra y en qué orden.
</p>

<p><strong>Módulos disponibles:</strong></p>

<ul>
  <li><code>os</code>: Nombre y arquitectura del sistema operativo</li>
  <li><code>kernel</code>: Versión del kernel</li>
  <li><code>hostname</code>: Nombre de host de la máquina</li>
  <li><code>user</code>: Nombre de usuario actual</li>
  <li><code>uptime</code>: Tiempo de actividad del sistema</li>
  <li><code>datetime</code>: Fecha y hora actuales</li>
  <li><code>packages</code>: Recuento de paquetes (pacman, dpkg, brew, scoop, etc.). También <code>packages:&lt;manager&gt;</code> para mostrar un solo gestor; consulte <a href="#package-count-modules">Módulos de recuento de paquetes</a>.</li>
  <li><code>shell</code>: Shell actual (bash, zsh, powershell, etc.)</li>
  <li><code>terminal</code>: Emulador de terminal actual</li>
  <li><code>wm</code>: Gestor de ventanas / entorno de escritorio</li>
  <li><code>cpu</code>: Modelo y frecuencia de la CPU</li>
  <li><code>cpu:temp</code>: Temperatura de la CPU (Linux, hwmon/thermal)</li>
  <li><code>cpu:power</code>: Consumo de la CPU (Linux, RAPL/hwmon)</li>
  <li><code>cpu:vendor</code>: Fabricante de la CPU y familia/modelo/stepping (Linux/macOS/Windows)</li>
  <li><code>cpu:microcode</code>: Revisión de microcódigo de la CPU (Linux/macOS/Windows)</li>
  <li><code>cpu:topology</code>: Zócalos (sockets), núcleos físicos e hilos de la CPU (Linux/Windows)</li>
  <li><code>cpu:caches</code>: Niveles y tamaños de caché de la CPU (Linux/Windows)</li>
  <li><code>virtualization</code>: Detección de hipervisor y contenedores (Linux/macOS/Windows)</li>
  <li><code>cgroup</code>: Versión actual de cgroup, límites de memoria/CPU/PID/IO y PSI (Linux)</li>
  <li><code>gpu</code>: Modelo de GPU</li>
  <li><code>memory</code>: Uso de RAM</li>
  <li><code>swap</code>: Uso de memoria swap</li>
  <li><code>disk</code>: Uso de disco (primer disco)</li>
  <li><code>disk:health</code>: Estado SMART del primer disco (Linux/Windows)</li>
  <li><code>disk:io</code>: Contadores de E/S del primer disco (Linux/Windows)</li>
  <li><code>disk:inodes</code>: Uso de inodos del primer disco (Linux)</li>
  <li><code>disk:partitions</code>: Particiones montadas con tamaño, sistema de archivos y opciones de montaje (Linux/Windows)</li>
  <li><code>disk:devices</code>: Dispositivos de almacenamiento físico, modelo, tamaño y HDD/SSD (Linux/Windows)</li>
  <li><code>power_supplies</code>: Baterías, UPS, red eléctrica, fuentes USB e inalámbricas (Linux/macOS/Windows)</li>
  <li><code>sensors</code>: Sensores de hardware (temperatura, ventilador, voltaje, potencia, humedad, energía, PWM) con unidades y alarmas (Linux/macOS)</li>
  <li><code>firmware</code>: Inventario de BIOS, placa base y chasis (Linux/Windows)</li>
  <li><code>memory:hardware</code>: Módulos de memoria SMBIOS y ranuras ocupadas/vacías (Linux/Windows)</li>
  <li><code>pci</code>: Dispositivos PCI con controlador, enlace PCIe, NUMA y detalles de IOMMU (Linux/Windows)</li>
  <li><code>displays</code>: Inventario de pantallas conectadas y tamaño físico (Linux/Windows)</li>
  <li><code>battery</code>: Porcentaje y estado de la batería</li>
  <li><code>local_ip</code>: Dirección IPv4 local</li>
  <li><code>local_ip:v6</code>: Dirección IPv6 local</li>
  <li><code>public_ip</code>: Dirección IP pública (requiere acceso a la red)</li>
  <li><code>interfaces</code>: Interfaces de red</li>
  <li><code>interfaces:link</code>: Estado del enlace, velocidad, dúplex, portadora y contadores de descartes/errores (Linux/macOS/Windows)</li>
  <li><code>neighbors</code>: Tabla de vecinos ARP/NDP (Linux/macOS/Windows)</li>
  <li><code>dns</code>: Servidores DNS configurados (Linux/Windows)</li>
  <li><code>wifi</code>: SSID inalámbrico, señal y frecuencia (Linux/Windows)</li>
  <li><code>palette</code>: Paleta de colores</li>
</ul>

<p>
  Los módulos con dos puntos (<code>cpu:*</code>, <code>disk:*</code>,
  <code>packages:*</code>, <code>interfaces:link</code>, <code>local_ip:v6</code>,
  <code>memory:hardware</code>) son submódulos opcionales. Los sondeos extendidos se ejecutan
  solo cuando la clave está presente en <code>modules</code>, devuelven
  <code>N/A</code> cuando la plataforma o el hardware no pueden proporcionar datos, y
  acotan y sanean la salida de las listas. Use <code>xfetch --list-modules</code> para obtener la
  lista canónica y las plataformas compatibles.
</p>

<h2 id="package-count-modules">Módulos de recuento de paquetes</h2>

<p>
  El módulo <code>packages</code> muestra el recuento total de paquetes, uniendo cada gestor detectado en una sola línea:
</p>

<pre><code class="language-plain">1090 (pacman) + 21 (aur) + 0 (flatpak)</code></pre>

<p>
  Para mostrar <strong>un solo gestor</strong> —como su propia línea de módulo—, use la clave <code>packages:&lt;manager&gt;</code>. El nombre del gestor debe coincidir con la etiqueta que aparece entre paréntesis en la salida de <code>packages</code>.
</p>

<pre><code class="language-jsonc">{
    // Arch: paquetes oficiales en una línea, paquetes de AUR en otra
    "modules": ["os", "kernel", "packages:pacman", "packages:aur"]
}</code></pre>

<p><strong>Etiquetas de gestor por plataforma:</strong></p>

<table>
  <thead>
    <tr><th>Clave</th><th>Plataforma</th><th>Recuento</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>packages</code></td><td>todas</td>
      <td>Todos los gestores detectados, unidos horizontalmente con <code> + </code>.</td>
    </tr>
    <tr>
      <td><code>packages:pacman</code></td><td>Arch (pacman)</td>
      <td>Solo paquetes de repositorios oficiales (<code>pacman -Qn</code>); recurre a la base de datos local cuando el binario no está disponible.</td>
    </tr>
    <tr>
      <td><code>packages:aur</code></td><td>Arch (pacman)</td>
      <td>Paquetes de AUR e instalados manualmente (<code>pacman -Qm</code>).</td>
    </tr>
    <tr>
      <td><code>packages:xpm</code></td><td>X Linux (xpm)</td>
      <td>Paquetes instalados visibles para xpm (su base de datos más la base de datos local de pacman que comparte).</td>
    </tr>
    <tr>
      <td><code>packages:xp</code></td><td>X Linux (xpm)</td>
      <td>Paquetes nativos de X instalados desde el repositorio <code>x</code> (subconjunto de <code>xpm</code>).</td>
    </tr>
    <tr>
      <td><code>packages:xpm-aur</code></td><td>X Linux (xpm-aur)</td>
      <td>Paquetes de AUR instalados rastreados por xpm-aur.</td>
    </tr>
    <tr>
      <td><code>packages:dpkg</code></td><td>Debian, Ubuntu</td>
      <td>Paquetes de apt.</td>
    </tr>
    <tr>
      <td><code>packages:rpm</code></td><td>Fedora, RHEL, openSUSE</td>
      <td>Paquetes RPM.</td>
    </tr>
    <tr>
      <td><code>packages:apk</code></td><td>Alpine</td>
      <td>Paquetes de Alpine.</td>
    </tr>
    <tr>
      <td><code>packages:xbps-query</code></td><td>Void</td>
      <td>Paquetes de Void.</td>
    </tr>
    <tr>
      <td><code>packages:portage</code></td><td>Gentoo</td>
      <td>Paquetes de Portage.</td>
    </tr>
    <tr>
      <td><code>packages:nix-env</code></td><td>NixOS</td>
      <td>Paquetes del perfil de usuario (<code>nix-env -q</code>).</td>
    </tr>
    <tr>
      <td><code>packages:flatpak</code></td><td>Linux</td>
      <td>Aplicaciones Flatpak (cuando está instalado).</td>
    </tr>
    <tr>
      <td><code>packages:snap</code></td><td>Linux</td>
      <td>Paquetes Snap (solo cuando snapd está en ejecución).</td>
    </tr>
    <tr>
      <td><code>packages:brew</code></td><td>macOS</td>
      <td>Fórmulas de Homebrew.</td>
    </tr>
    <tr>
      <td><code>packages:scoop</code></td><td>Windows</td>
      <td>Aplicaciones de Scoop.</td>
    </tr>
    <tr>
      <td><code>packages:winget</code></td><td>Windows</td>
      <td>Aplicaciones instaladas a través de la fuente de winget.</td>
    </tr>
  </tbody>
</table>

<blockquote>
  <strong>Notas:</strong>
  <ul>
    <li>Un gestor solo aparece cuando está instalado y detectado; un mismo gestor puede producir varias etiquetas (p. ej., <code>pacman</code> y <code>aur</code> en Arch).</li>
    <li>Una clave <code>packages:&lt;manager&gt;</code> cuya etiqueta no se detectó no renderiza nada: se omite la línea del módulo, sin ningún error.</li>
    <li>No existe una representación vertical/en lista integrada del desglose completo; añada una clave <code>packages:&lt;manager&gt;</code> por gestor para obtener una línea por cada uno.</li>
  </ul>
</blockquote>

<h2>Logos y arte ASCII</h2>

<p>
  Puede mostrar logos personalizados mediante archivos de texto o imágenes.
</p>

<h3>Sistema de color para logos ASCII</h3>

<p>
  xfetch admite dos métodos para colorear logos ASCII:
</p>

<h4>1. Códigos de escape ANSI en archivos ASCII personalizados</h4>

<p>
  Cuando usa un archivo de logo ASCII personalizado (mediante <code>logo_path</code> o <code>ascii</code>), puede incrustar <strong>códigos de escape ANSI</strong> directamente en el archivo de texto para añadir colores. La terminal interpreta los códigos de escape para renderizar texto con color.
</p>

<p><strong>Formato:</strong> <code>\x1b[&lt;code&gt;m</code> o <code>\033[&lt;code&gt;m</code></p>

<p><strong>Códigos de color de primer plano disponibles:</strong></p>

<table>
  <thead>
    <tr><th>Color</th><th>Código</th><th>Ejemplo</th></tr>
  </thead>
  <tbody>
    <tr><td>Negro</td><td>30</td><td><code>\x1b[30mText\x1b[0m</code></td></tr>
    <tr><td>Rojo</td><td>31</td><td><code>\x1b[31mText\x1b[0m</code></td></tr>
    <tr><td>Verde</td><td>32</td><td><code>\x1b[32mText\x1b[0m</code></td></tr>
    <tr><td>Amarillo</td><td>33</td><td><code>\x1b[33mText\x1b[0m</code></td></tr>
    <tr><td>Azul</td><td>34</td><td><code>\x1b[34mText\x1b[0m</code></td></tr>
    <tr><td>Magenta</td><td>35</td><td><code>\x1b[35mText\x1b[0m</code></td></tr>
    <tr><td>Cian</td><td>36</td><td><code>\x1b[36mText\x1b[0m</code></td></tr>
    <tr><td>Blanco</td><td>37</td><td><code>\x1b[37mText\x1b[0m</code></td></tr>
    <tr><td>Gris</td><td>90</td><td><code>\x1b[90mText\x1b[0m</code></td></tr>
  </tbody>
</table>

<p><strong>Modo de 256 colores:</strong> <code>\x1b[38;5;&lt;n&gt;m</code>, donde &lt;n&gt; es 0-255</p>

<p><strong>RGB de color verdadero (True Color):</strong> <code>\x1b[38;2;&lt;r&gt;;&lt;g&gt;;&lt;b&gt;m</code></p>

<p><strong>Código de restablecimiento:</strong> <code>\x1b[0m</code> (restablece todo el formato)</p>

<p><strong>Ejemplo de logo ASCII con colores (<code>x_logo.txt</code>):</strong></p>

<pre><code class="language-plain">\x1b[36m      \\\\\\      ///
\x1b[36m       \\\\\\    ///
\x1b[35m        \\\\\\  ///
\x1b[35m         \\\\///
\x1b[33m         ///\\\\
\x1b[33m        ///  \\\\\\
\x1b[32m       ///    \\\\\\
\x1b[32m      ///      \\\\\</code></pre>

<p>Esto crea un efecto de degradado de cian a verde.</p>

<h4>2. Color predeterminado del logo ASCII</h4>

<p>
  Cuando <strong>no se especifica ningún logo personalizado</strong>, xfetch usa un logo ASCII predeterminado integrado. Este logo se renderiza con un <strong>color gris</strong> (<code>RGB: 128, 128, 128</code>) aplicado mediante código.
</p>

<p>
  El color se define en <code>src/ui/print.rs</code> (<code>DEFAULT_LOGO_COLOR</code>) mediante crossterm:
</p>

<pre><code class="language-rust">SetForegroundColor(Color::Rgb { r: 128, g: 128, b: 128 })</code></pre>

<blockquote><strong>Nota:</strong> Los logos ASCII personalizados omiten este coloreado automático y usan sus propios códigos ANSI incrustados.</blockquote>

<h3>Logos de texto/ASCII</h3>

<p>
  Cree un archivo de texto (p. ej., <code>logo.txt</code>). Puede usar códigos de escape ANSI para los colores en este archivo.
</p>

<pre><code class="language-jsonc">{
    // Puede usar la tilde (~) para el directorio de inicio
    &quot;logo_path&quot;: &quot;~/.config/xfetch/logos/arch.txt&quot;,
    // ...
}</code></pre>

<h3>Opciones del logo ASCII</h3>

<table>
  <thead>
    <tr><th>Campo</th><th>Tipo</th><th>Predeterminado</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>logo_color</code></td><td>string</td><td>ninguno</td>
      <td>Color aplicado al logo ASCII. Acepta nombres (<code>&quot;Cyan&quot;</code>), índices de 256 colores (<code>&quot;196&quot;</code>) y RGB hexadecimal (<code>&quot;#FF0000&quot;</code>). También se aplica a los logos animados; las líneas que ya contienen códigos ANSI no se modifican.</td>
    </tr>
    <tr>
      <td><code>logo_padding</code></td><td>number</td><td>0</td>
      <td>Espacios iniciales añadidos antes del logo (y de sus fotogramas cuando es animado).</td>
    </tr>
    <tr>
      <td><code>logo_type</code></td><td>string</td><td><code>&quot;auto&quot;</code></td>
      <td><code>&quot;auto&quot;</code> detecta por la extensión del archivo, <code>&quot;ascii&quot;</code> fuerza la renderización de texto y <code>&quot;image&quot;</code> fuerza la renderización de imagen.</td>
    </tr>
  </tbody>
</table>

<pre><code class="language-jsonc">{
    &quot;ascii&quot;: &quot;~/.config/xfetch/logos/arch.txt&quot;,
    &quot;logo_color&quot;: &quot;#00FF87&quot;,
    &quot;logo_padding&quot;: 2
}</code></pre>

<h3>Imágenes</h3>

<p>
  xfetch muestra logos PNG y JPEG mediante el protocolo de gráficos nativo de Kitty y recurre a la renderización por bloques medios (half-block) en terminales sin soporte de gráficos (incluidos tmux, zellij y screen). No se admiten SVG ni Sixel.
</p>

<pre><code class="language-jsonc">{
    &quot;logo_path&quot;: &quot;/path/to/logo.png&quot;,
    // ...
}</code></pre>

<h4>Opciones del logo de imagen</h4>

<table>
  <thead>
    <tr><th>Campo</th><th>Tipo</th><th>Predeterminado</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>logo_width</code></td><td>number</td><td>automático (28 % del ancho de la terminal, limitado a 12-42)</td>
      <td>Ancho explícito de la imagen en columnas de terminal.</td>
    </tr>
    <tr>
      <td><code>logo_height</code></td><td>number</td><td>automático</td>
      <td>Alto explícito de la imagen en filas de terminal.</td>
    </tr>
    <tr>
      <td><code>logo_gap</code></td><td>number</td><td>12</td>
      <td>Espacio (en columnas) entre el logo y el texto de los módulos.</td>
    </tr>
    <tr>
      <td><code>logo_kitty</code></td><td>boolean</td><td><code>true</code></td>
      <td>Usa el protocolo de gráficos nativo de Kitty cuando se ejecuta dentro de Kitty; establezca <code>false</code> para recurrir a la renderización por bloques medios.</td>
    </tr>
    <tr>
      <td><code>logo_kitty_transfer</code></td><td>string</td><td><code>&quot;inline&quot;</code></td>
      <td>Cómo recibe Kitty los píxeles: <code>&quot;inline&quot;</code> los incrusta en el escape gráfico; <code>&quot;file&quot;</code> los escribe en un archivo temporal que Kitty lee y elimina. <code>&quot;file&quot;</code> recurre a inline si falla y se ignora fuera de Kitty.</td>
    </tr>
  </tbody>
</table>

<p>
  <code>logo_kitty_transfer</code> solo se aplica a la ruta nativa de Kitty. Con
  <code>&quot;inline&quot;</code> (el valor predeterminado), los píxeles viajan codificados en base64
  dentro de la secuencia de escape, sin acceso al sistema de archivos. Con
  <code>&quot;file&quot;</code>, los mismos píxeles RGBA sin procesar se escriben en un archivo
  temporal único y solo se envía su ruta; Kitty lee el archivo y lo elimina
  tras renderizarlo. Esto reduce los datos escritos en la terminal para logos
  grandes. Los archivos se crean en el directorio temporal del sistema con
  permisos solo para el propietario; Kitty los elimina después de leerlos y los
  restos obsoletos se depuran en ejecuciones posteriores. Si el archivo no se puede crear o escribir, xfetch recurre a
  <code>&quot;inline&quot;</code> automáticamente, de modo que la imagen se sigue renderizando.
</p>

<pre><code class="language-jsonc">{
    &quot;logo_path&quot;: &quot;~/.config/xfetch/logos/logo.png&quot;,
    &quot;logo_kitty_transfer&quot;: &quot;file&quot;
}</code></pre>

<h2>Animación del logo (plugin)</h2>

<p>
  xfetch puede animar el logo ASCII mediante un plugin externo. La animación solo se ejecuta en terminales TTY y solo para logos ASCII (no para imágenes).
</p>

<pre><code class="language-jsonc">{
    &quot;logo_animation&quot;: {
        &quot;plugin&quot;: &quot;animate-logo&quot;,
        &quot;style&quot;: &quot;frame&quot;,
        &quot;fps&quot;: 6,
        &quot;duration_ms&quot;: 8000,
        &quot;loop&quot;: true,
        &quot;frames_path&quot;: &quot;~/.config/xfetch/logos/fox.txt&quot;
    }
}</code></pre>

<table>
  <thead>
    <tr><th>Campo</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr><td><code>plugin</code></td><td>Nombre corto del plugin o ruta completa al ejecutable.</td></tr>
    <tr><td><code>style</code></td><td>Estilo de animación: <code>sweep</code> (predeterminado), <code>wave</code>, <code>rainbow</code>, <code>sparkle</code>, <code>breathing</code>, <code>frame</code> o <code>none</code>.</td></tr>
    <tr><td><code>fps</code></td><td>Fotogramas por segundo (velocidad de la animación).</td></tr>
    <tr><td><code>duration_ms</code></td><td>Duración total de la animación en milisegundos. Solo se respeta fuera del modo daemon.</td></tr>
    <tr><td><code>loop</code></td><td>Repite la animación en bucle (<code>true</code>/<code>false</code>). Solo se respeta fuera del modo daemon.</td></tr>
    <tr><td><code>frames_path</code></td><td>Origen de fotogramas para el estilo <code>frame</code>: un único archivo con fotogramas separados por una línea que contiene <code>===</code>, o un array de archivos (uno por fotograma).</td></tr>
  </tbody>
</table>

<blockquote>
  <strong>Nota:</strong> Con <code>"daemon": true</code>, la animación se ejecuta como un bucle infinito fijado en la parte superior de la terminal y se ignoran <code>duration_ms</code>/<code>loop</code>. Para reproducir una animación finita que se detenga por sí sola, deje desactivado el modo daemon. Consulte <a href="DAEMON.md">DAEMON.md</a>.
</blockquote>

<p>
  Para la instalación de plugins y los detalles del protocolo, consulte <a href="PLUGINS.md">PLUGINS.md</a>.
</p>

<h2>Modo daemon</h2>

<p>
  El modo daemon fija un fetch animado en la parte superior de la terminal y lo repite en bucle en segundo plano sin bloquear el prompt del shell.
</p>

<table>
  <thead>
    <tr><th>Campo</th><th>Tipo</th><th>Predeterminado</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>daemon</code></td><td>boolean</td><td><code>false</code></td>
      <td>Activa el modo daemon. Equivale a la opción de CLI <code>--daemon</code> (la opción de CLI anula el valor de la configuración).</td>
    </tr>
    <tr>
      <td><code>daemon_min_rows</code></td><td>number</td><td>6</td>
      <td>Número mínimo de filas de terminal que se dejan libres debajo del bloque fijado para la salida de comandos.</td>
    </tr>
  </tbody>
</table>

<p>
  Referencia completa, uso y solución de problemas: consulte <a href="DAEMON.md">DAEMON.md</a>.
</p>

<h3>Daemon de estadísticas en vivo</h3>

<p>
  <code>daemon_live</code> fija el bloque del fetch en la parte superior de la terminal y
  vuelve a sondear un subconjunto ligero de módulos cada <code>daemon_live_refresh</code> segundos
  (cpu, memory, battery, datetime, ...), para que el fetch fijado se mantenga en vivo. La activación es
  solo mediante configuración; desactívelo desde la terminal con <code>--no-daemon-live</code> y deténgalo
  con <code>--daemon-live-stop</code>. El daemon de logo animado no se ve afectado.
</p>

<table>
  <thead>
    <tr><th>Campo</th><th>Tipo</th><th>Predeterminado</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>daemon_live</code></td><td>boolean</td><td><code>false</code></td>
      <td>Activa el daemon de estadísticas en vivo.</td>
    </tr>
    <tr>
      <td><code>daemon_live_refresh</code></td><td>number</td><td>según la plataforma</td>
      <td>Segundos entre actualizaciones (Linux 2, macOS 3, Windows 5).</td>
    </tr>
    <tr>
      <td><code>daemon_live_modules</code></td><td>array</td><td>según la plataforma</td>
      <td>Módulos que se muestran/actualizan; de forma predeterminada, el conjunto en vivo de la plataforma definido en <code>platform/&lt;os&gt;/live.rs</code>.</td>
    </tr>
    <tr>
      <td><code>daemon_live_reload</code></td><td>boolean</td><td><code>false</code></td>
      <td>Recarga en caliente: vigila la configuración (y el tema activo) y vuelve a aplicar los cambios sin reiniciar. Opción de CLI equivalente: <code>--daemon-live-reload</code>.</td>
    </tr>
  </tbody>
</table>

<pre><code class="language-jsonc">{
    "daemon_live": true,
    "daemon_live_refresh": 2,
    "daemon_live_reload": true,
    "daemon_live_modules": ["cpu", "memory", "battery", "datetime"]
}</code></pre>

<p>
  Referencia completa: consulte la sección «Live Stats Daemon» (Daemon de estadísticas en vivo) en <a href="DAEMON.md">DAEMON.md</a>.
</p>

<h2>Proveedores de configuración (extensiones)</h2>

<p>
  Las extensiones se ejecutan al cargar la configuración y pueden modificar o reemplazar la configuración efectiva. Se declaran con <code>config_providers</code>:
</p>

<pre><code class="language-jsonc">{
    &quot;config_providers&quot;: [
        {
            &quot;extension&quot;: &quot;config-roulette&quot;,
            &quot;args&quot;: {
                &quot;routes&quot;: &quot;~/.config/xfetch/routes.json&quot;,
                &quot;strategy&quot;: &quot;random&quot;
            }
        }
    ]
}</code></pre>

<p>
  Referencia completa: consulte <a href="EXTENSIONS.md">EXTENSIONS.md</a>.
</p>

<h2>Plugins de información</h2>

<p>
  Los plugins pueden aportar líneas de módulo adicionales. Se declaran con <code>info_plugins</code>, cada uno con un nombre/ruta de <code>plugin</code> y <code>args</code> opcionales:
</p>

<pre><code class="language-jsonc">{
    &quot;info_plugins&quot;: [
        {
            &quot;plugin&quot;: &quot;weather&quot;,
            &quot;args&quot;: { &quot;city&quot;: &quot;Madrid&quot; }
        }
    ]
}</code></pre>

<h2>Capas</h2>

<p>
  Las <strong>capas</strong> (layers) son características completas que se instalan como
  <code>xfetch-layer-&lt;name&gt;</code> y se invocan directamente como
  <code>xfetch &lt;name&gt; [args...]</code>. La lista <code>layers</code>
  habilita sus hooks (ganchos) de fetch; basta con instalar una capa para usar sus comandos.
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

<table>
  <thead>
    <tr><th>Campo</th><th>Tipo</th><th>Predeterminado</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>layer</code></td><td>string</td><td>—</td>
      <td>Nombre de la capa instalada (binario <code>xfetch-layer-&lt;name&gt;</code>).</td>
    </tr>
    <tr>
      <td><code>hooks</code></td><td>array</td><td><code>[]</code></td>
      <td>Hooks habilitados: <code>pre_fetch</code> (reemplaza la configuración resuelta) y <code>post_render</code> (reemplaza las líneas de contenido).</td>
    </tr>
    <tr>
      <td><code>args</code></td><td>object</td><td>ninguno</td>
      <td>Argumentos de forma libre que se pasan a cada hook.</td>
    </tr>
    <tr>
      <td><code>timeout_secs</code></td><td>number</td><td>30</td>
      <td>Límite de seguridad de la capa nativa; <code>0</code> lo desactiva. Las capas Wasm usan el límite del manifiesto.</td>
    </tr>
  </tbody>
</table>

<p>
  Referencia completa: consulte <a href="LAYERS.md">LAYERS.md</a>.
</p>

<h2>Efectos (animaciones de introducción)</h2>

<p>
  Los <strong>efectos</strong> animan la forma en que aparece la información al iniciar xfetch. El núcleo renderiza las líneas de los módulos, las entrega a un binario de efecto y reproduce los fotogramas devueltos antes de asentarse en el contenido final; por ejemplo, una introducción «decrypt» que descifra cada línea.
</p>

<p>
  Los efectos son <strong>opcionales (opt-in)</strong>: no ocurre nada cuando el binario del efecto no está instalado y el fetch se renderiza con normalidad. Se pueden encadenar varios efectos; se reproducen en secuencia.
</p>

<pre><code class="language-jsonc">{
    &quot;effects&quot;: [
        { &quot;plugin&quot;: &quot;glitch&quot;, &quot;duration_ms&quot;: 700, &quot;fps&quot;: 30 },
        { &quot;plugin&quot;: &quot;decrypt&quot;, &quot;duration_ms&quot;: 1500, &quot;fps&quot;: 30 }
    ]
}</code></pre>

<p><strong>Instalación:</strong> coloque el binario del efecto (<code>xfetch-effect-&lt;name&gt;</code>) en <code>~/.config/xfetch/effects/</code> (o en cualquier ubicación del PATH). Las implementaciones de efectos se recopilan en el repositorio <code>xfetch-cli/effects</code>.</p>

<table>
  <thead>
    <tr><th>Campo</th><th>Tipo</th><th>Predeterminado</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>plugin</code></td><td>string</td><td>—</td>
      <td>Nombre del efecto (binario <code>xfetch-effect-&lt;name&gt;</code>).</td>
    </tr>
    <tr>
      <td><code>style</code></td><td>string</td><td>ninguno</td>
      <td>Selector de estilo específico del efecto, que se pasa al efecto.</td>
    </tr>
    <tr>
      <td><code>duration_ms</code></td><td>number</td><td>valor predeterminado del efecto</td>
      <td>Duración total de la animación en milisegundos.</td>
    </tr>
    <tr>
      <td><code>fps</code></td><td>number</td><td>valor predeterminado del efecto</td>
      <td>Fotogramas por segundo.</td>
    </tr>
    <tr>
      <td><code>args</code></td><td>object</td><td>ninguno</td>
      <td>Parámetros de forma libre que se pasan al efecto.</td>
    </tr>
    <tr>
      <td><code>timeout_secs</code></td><td>number</td><td>30</td>
      <td>Red de seguridad: finaliza el proceso del efecto si se ejecuta durante más tiempo. Si no se establece, se usa el valor predeterminado de 30 s; <code>0</code> desactiva el límite.</td>
    </tr>
  </tbody>
</table>

<p>
  El protocolo de efectos reside en <code>xfetch-effect-api</code> (<code>xfetch-cli/api</code>). Las implementaciones de efectos se recopilan en <a href="https://github.com/xfetch-cli/effects">xfetch-cli/effects</a>; instálelas con <code>xfetch effects install &lt;name&gt;</code>. Consulte <a href="EFFECTS.md">EFFECTS.md</a>.
</p>

<h2>Estilo de la paleta</h2>

<p>
  El módulo <code>palette</code> se puede renderizar en distintos estilos mediante <code>palette_style</code>:
</p>

<ul>
  <li><code>squares</code> (predeterminado)</li>
  <li><code>circles</code></li>
  <li><code>triangles</code></li>
  <li><code>lines</code></li>
</ul>

<pre><code class="language-jsonc">{
    &quot;palette_style&quot;: &quot;circles&quot;
}</code></pre>

<h2>Privacidad y caché</h2>

<table>
  <thead>
    <tr><th>Campo</th><th>Tipo</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>disable_ip_fetching</code></td><td>boolean</td>
      <td>Omite la solicitud de red para el módulo <code>public_ip</code>.</td>
    </tr>
    <tr>
      <td><code>share_hide</code></td><td>array of strings</td>
      <td>Claves de módulo adicionales que oculta <code>xfetch --share</code>. Los módulos identificativos siempre se ocultan. Ocultar <code>packages</code> también oculta <code>packages:&lt;manager&gt;</code>, y ocultar <code>plugin</code> oculta todas las claves de plugin.</td>
    </tr>
    <tr>
      <td><code>disable_cache</code></td><td>boolean</td>
      <td>Desactiva la caché en disco que se usa para los sondeos lentos (p. ej., el recuento de paquetes).</td>
    </tr>
    <tr>
      <td><code>os_wsl_style</code></td><td>string</td>
      <td>Presentación del SO en WSL (solo Linux): <code>off</code> (nombre simple), <code>minimal</code> (añade <code>(WSL)</code>), <code>full</code> (añade la versión de WSL y WSLg). Predeterminado: <code>minimal</code>.</td>
    </tr>
  </tbody>
</table>

<p>
  <code>share_hide</code> añade módulos al filtro de privacidad del modo de compartir. No
  reemplaza la lista oculta integrada. Use
  <code>xfetch --list-modules</code> para enumerar las claves de módulo válidas.
</p>

<pre><code class="language-jsonc">{
    &quot;share_hide&quot;: [&quot;disk&quot;, &quot;battery&quot;]
}</code></pre>

<h2>Diseños</h2>

<h3>Diseño predeterminado</h3>

<p>
  El diseño de fetch estándar «lado a lado» (&quot;side-by-side&quot;).
</p>

<pre><code class="language-jsonc">{
    &quot;layout&quot;: null // o omita este campo
}</code></pre>

<h3>Diseño Pac-Man</h3>

<p>
  Un diseño enmarcado en caja con encabezado y pie de página personalizados, inspirado en Pac-Man.
</p>

<pre><code class="language-jsonc">{
    &quot;layout&quot;: &quot;pacman&quot;,
    // Iconos que se muestran en el borde superior
    &quot;header_icons&quot;: [&quot;ᗧ&quot;, &quot;●&quot;, &quot;●&quot;, &quot;●&quot;],
    // Texto que se muestra en el borde inferior
    &quot;footer_text&quot;: &quot;GAME OVER&quot;
}</code></pre>

<h2>Iconos y emojis</h2>

<p>
  Puede personalizar el icono que se muestra junto a cada módulo. Puede usar emojis estándar o Nerd Fonts.
</p>

<pre><code class="language-jsonc">{
    &quot;icons&quot;: {
        &quot;os&quot;: &quot;&quot;,      // Icono de Arch Linux (Nerd Font)
        &quot;cpu&quot;: &quot;󰧑&quot;,    // Icono de cerebro (Nerd Font)
        &quot;memory&quot;: &quot;RAM:&quot; // Texto sin formato
    }
}</code></pre>

<h2>Colores</h2>

<p>
  Puede establecer el color del icono/etiqueta de cada módulo.
</p>

<p><strong>Colores disponibles:</strong></p>

<ul>
  <li><code>Black</code></li>
  <li><code>Red</code></li>
  <li><code>Green</code></li>
  <li><code>Yellow</code></li>
  <li><code>Blue</code></li>
  <li><code>Magenta</code></li>
  <li><code>Cyan</code></li>
  <li><code>White</code></li>
  <li><code>Grey</code> (o <code>Gray</code>)</li>
  <li><code>DarkGrey</code> (o <code>DarkGray</code>)</li>
  <li><code>DarkRed</code></li>
  <li><code>DarkGreen</code></li>
  <li><code>DarkYellow</code></li>
  <li><code>DarkBlue</code></li>
  <li><code>DarkMagenta</code></li>
  <li><code>DarkCyan</code></li>
</ul>

<p>
  Los nombres de color no distinguen mayúsculas de minúsculas. El mapa <code>colors</code> también acepta
  índices de 256 colores (por ejemplo, <code>&quot;196&quot;</code>) y RGB hexadecimal
  (por ejemplo, <code>&quot;#FF8800&quot;</code>), los mismos formatos que
  <code>logo_color</code>. Los valores no reconocidos recurren al blanco e imprimen una
  advertencia una sola vez.
</p>

<pre><code class="language-jsonc">{
    &quot;colors&quot;: {
        &quot;os&quot;: &quot;Cyan&quot;,
        &quot;cpu&quot;: &quot;#FF8800&quot;,
        &quot;memory&quot;: &quot;196&quot;
    }
}</code></pre>

<h2>Claves (etiquetas)</h2>

<p>
  De forma predeterminada, xfetch renderiza cada módulo como <code>icon value</code>. Para mostrar también la etiqueta del módulo, active <code>show_keys</code>; use <code>key_width</code> para rellenar las etiquetas hasta un número fijo de columnas de modo que los valores queden alineados verticalmente. Para renombrar u ocultar claves por módulo y reescribir valores con plantillas, consulte <a href="submodules_configuration.md">SUBMODULES_CONFIGURATION.md</a>.
</p>

<table>
  <thead>
    <tr><th>Campo</th><th>Tipo</th><th>Predeterminado</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>show_keys</code></td><td>boolean</td><td><code>false</code></td>
      <td>Renderiza <code>key: value</code> en los diseños de estilo con iconos (classic, section, compact, custom-x y sus variantes box).</td>
    </tr>
    <tr>
      <td><code>key_width</code></td><td>number</td><td>automático</td>
      <td>Rellena la clave hasta este número de columnas antes del separador <code>:</code>. Se aplica allí donde se muestran las claves, incluidos <code>section</code> y <code>minimal</code>.</td>
    </tr>
  </tbody>
</table>

<pre><code class="language-jsonc">{
    &quot;show_keys&quot;: true,
    &quot;key_width&quot;: 12
}</code></pre>

<h2>Renombrar claves: <code>labels</code></h2>

<p>
  El mapa <code>labels</code> cambia el nombre de la clave que se muestra para cualquier módulo, en todos los diseños (classic y variantes, compact, minimal, section, section-box, tree, custom-x). Una cadena vacía oculta la clave: la fila muestra solo <code>icon value</code>. Los módulos sin entrada conservan su nombre.
</p>

<table>
  <thead>
    <tr><th>Campo</th><th>Tipo</th><th>Predeterminado</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>labels</code></td><td>object</td><td><code>{}</code></td>
      <td>Etiquetas de clave por módulo: <code>&quot;cpu&quot;: &quot;procesador&quot;</code> renombra la clave de la fila; <code>&quot;cpu&quot;: &quot;&quot;</code> la oculta. Los colores siguen usando la clave de módulo sin procesar.</td>
    </tr>
  </tbody>
</table>

<pre><code class="language-jsonc">{
    &quot;labels&quot;: {
        &quot;cpu&quot;: &quot;procesador&quot;,
        &quot;gpu&quot;: &quot;&quot;
    }
}</code></pre>

<h2>Plantillas de valores: <code>formats</code></h2>

<p>
  El mapa <code>formats</code> reemplaza el valor de un módulo por una plantilla. Los marcadores <code>{field}</code> se sustituyen por los campos del módulo; los marcadores desconocidos se renderizan vacíos y <code>{{</code> / <code>}}</code> escapan llaves literales. Los módulos sin entrada conservan su salida predeterminada.
</p>

<table>
  <thead>
    <tr><th>Módulo</th><th>Campos</th><th>Ejemplo</th></tr>
  </thead>
  <tbody>
    <tr>
      <td>todos los módulos</td>
      <td><code>{value}</code> (salida actual), <code>{key}</code> (nombre del módulo)</td>
      <td><code>&quot;os&quot;: &quot;Sistema: {value}&quot;</code></td>
    </tr>
    <tr>
      <td><code>cpu</code></td>
      <td><code>{brand}</code> (sin procesar), <code>{model}</code> (limpio), <code>{cores}</code>, <code>{freq}</code></td>
      <td><code>&quot;cpu&quot;: &quot;{model} · {cores} núcleos · {freq}&quot;</code></td>
    </tr>
    <tr>
      <td><code>gpu</code></td>
      <td><code>{name}</code>, <code>{vendor}</code>, <code>{model}</code>, <code>{vram}</code></td>
      <td><code>&quot;gpu&quot;: &quot;{vendor} {model}&quot;</code></td>
    </tr>
  </tbody>
</table>

<p>
  Por ejemplo, <code>Intel(R) Core(TM) i5-7400 CPU @ 3.00GHz (4) @ 3.00 GHz</code> se convierte en <code>Intel Core i5-7400</code> con <code>{model}</code>, y <code>NVIDIA GeForce GTX 1060 6GB</code> se convierte en <code>NVIDIA GTX 1060</code> con <code>{vendor} {model}</code>.
</p>

<pre><code class="language-jsonc">{
    &quot;formats&quot;: {
        &quot;cpu&quot;: &quot;{model} ({cores}) @ {freq}&quot;,
        &quot;gpu&quot;: &quot;{vendor} {model}&quot;
    }
}</code></pre>

<h2>Ejemplo completo</h2>

<pre><code class="language-jsonc">{
    &quot;ascii&quot;: &quot;~/.config/xfetch/logos/ghost.txt&quot;,
    &quot;logo_gap&quot;: 8,
    &quot;logo_color&quot;: &quot;Cyan&quot;,
    &quot;show_keys&quot;: true,
    &quot;key_width&quot;: 12,
    &quot;theme&quot;: &quot;berlin&quot;,
    &quot;layout&quot;: &quot;pacman&quot;,
    &quot;header_icons&quot;: [&quot;ᗧ&quot;, &quot;ᗣ&quot;, &quot;ᗣ&quot;],
    &quot;footer_text&quot;: &quot;xfetch&quot;,
    &quot;palette_style&quot;: &quot;circles&quot;,
    &quot;logo_animation&quot;: {
        &quot;plugin&quot;: &quot;animate-logo&quot;,
        &quot;style&quot;: &quot;sweep&quot;,
        &quot;fps&quot;: 12,
        &quot;duration_ms&quot;: 1200,
        &quot;loop&quot;: false
    },
    &quot;modules&quot;: [
        &quot;os&quot;,
        &quot;kernel&quot;,
        &quot;cpu&quot;,
        &quot;memory&quot;,
        &quot;palette&quot;
    ],
    &quot;show_colors&quot;: true,
    &quot;icons&quot;: {
        &quot;os&quot;: &quot;&quot;,
        &quot;cpu&quot;: &quot;&quot;,
        &quot;memory&quot;: &quot;&quot;
    },
    &quot;colors&quot;: {
        &quot;os&quot;: &quot;Blue&quot;,
        &quot;cpu&quot;: &quot;Red&quot;,
        &quot;memory&quot;: &quot;Yellow&quot;
    }
}</code></pre>
