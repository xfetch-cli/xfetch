<h1>Interfaz de línea de comandos</h1>

<p>
  Esta página es la referencia completa de la línea de comandos de <strong>xfetch</strong>:
  opciones globales, modos de salida, sobrescrituras en tiempo de ejecución, cada subcomando,
  esquemas JSON, códigos de salida y notas por plataforma. Para la instalación, consulte
  <a href="INSTALLATION.md">INSTALLATION.md</a>; para las claves de configuración, consulte
  <a href="CONFIGURATION.md">CONFIGURATION.md</a>.
</p>

<h2>Sinopsis</h2>

<pre><code class="language-bash">xfetch [OPTIONS] [COMMAND]</code></pre>

<p>
  Sin ningún comando, xfetch renderiza el fetch. Las opciones globales pueden aparecer antes o
  después del subcomando. Las combinaciones de opciones no admitidas fallan con código de salida 2.
</p>

<h2>Opciones globales</h2>

<table>
  <thead>
    <tr><th>Opción</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr><td><code>-c, --config &lt;PATH&gt;</code></td><td>Use un archivo de configuración personalizado.</td></tr>
    <tr><td><code>--gen-config</code></td><td>Genere una configuración inicial. Consulte <a href="GEN_CONFIG.md">GEN_CONFIG.md</a>.</td></tr>
    <tr><td><code>--logo &lt;NAME&gt;</code></td><td>Logo para la configuración generada. Solo válido con <code>--gen-config</code>.</td></tr>
    <tr><td><code>--layout &lt;NAME&gt;</code></td><td>Sustituye el diseño en tiempo de ejecución. Con <code>--gen-config</code>, selecciona el diseño generado en su lugar.</td></tr>
    <tr><td><code>--theme &lt;NAME&gt;</code></td><td>Sustituye el tema en tiempo de ejecución. El tema debe existir.</td></tr>
    <tr><td><code>--list-layouts</code></td><td>Imprime todos los nombres de diseño aceptados por <code>--layout</code> y sale.</td></tr>
    <tr><td><code>--list-modules</code></td><td>Imprime todas las claves de módulo aceptadas en <code>modules</code> y sale.</td></tr>
    <tr><td><code>--clean-cache</code></td><td>Elimina la caché de paquetes y de IP pública.</td></tr>
    <tr><td><code>--backup</code></td><td>Respalda la configuración en uso, incluidos su tema y las rutas de config-roulette.</td></tr>
    <tr><td><code>--restore</code></td><td>Restaura el respaldo de configuración más reciente.</td></tr>
    <tr><td><code>--benchmark</code></td><td>Imprime líneas de benchmark del paso de recopilación de información.</td></tr>
    <tr><td><code>--daemon</code></td><td>Fija un fetch animado en la parte superior de la terminal. Consulte <a href="DAEMON.md">DAEMON.md</a>.</td></tr>
    <tr><td><code>--daemon-stop</code></td><td>Detiene el demonio de logo animado.</td></tr>
    <tr><td><code>--no-daemon-live</code></td><td>Desactiva el demonio de estadísticas en vivo para esta ejecución.</td></tr>
    <tr><td><code>--daemon-live-stop</code></td><td>Detiene el demonio de estadísticas en vivo.</td></tr>
    <tr><td><code>--daemon-live-reload</code></td><td>Fuerza una recarga en caliente del demonio de estadísticas en vivo.</td></tr>
    <tr><td><code>--json</code></td><td>Emite JSON legible por máquina.</td></tr>
    <tr><td><code>--share</code></td><td>Imprime un informe en texto plano para compartir, ocultando los módulos sensibles. Consulte <a href="#share-mode">Modo para compartir</a>.</td></tr>
    <tr><td><code>--tui</code></td><td>Abre el editor interactivo de configuración. Requiere una TTY. Consulte <a href="#interactive-tui">TUI interactiva</a>.</td></tr>
    <tr><td><code>--get &lt;KEY&gt;</code></td><td>Imprime solo las claves de módulo solicitadas. Repita la opción o use comas.</td></tr>
    <tr><td><code>--modules &lt;LIST&gt;</code></td><td>Sustituye la lista de módulos renderizada por una lista de claves separadas por comas.</td></tr>
    <tr><td><code>--only &lt;LIST&gt;</code></td><td>Alias de <code>--modules</code>.</td></tr>
    <tr><td><code>--color &lt;MODE&gt;</code></td><td><code>auto</code>, <code>always</code> o <code>never</code>. Predeterminado: <code>auto</code>.</td></tr>
    <tr><td><code>--no-color</code></td><td>Desactiva los colores. Equivale a <code>--color never</code>.</td></tr>
    <tr><td><code>--offline</code></td><td>Desactiva el acceso a la red: IP pública, catálogos, comprobaciones de actualizaciones, descarga de logos e instalaciones remotas de complementos.</td></tr>
    <tr><td><code>--no-cache</code></td><td>Omite la caché de paquetes y de IP pública durante esta ejecución.</td></tr>
    <tr><td><code>--quiet</code></td><td>Suprime la salida informativa. Los resultados de los comandos se siguen imprimiendo.</td></tr>
    <tr><td><code>--verbose</code></td><td>Imprime diagnósticos adicionales en stderr. Equivale a <code>--log-level debug</code>.</td></tr>
    <tr><td><code>--log-level &lt;LEVEL&gt;</code></td><td><code>off</code>, <code>error</code>, <code>warn</code>, <code>info</code>, <code>debug</code> o <code>trace</code>. Tiene prioridad sobre <code>--quiet</code>/<code>--verbose</code>.</td></tr>
    <tr><td><code>--log-json</code></td><td>Emite los registros como líneas JSON en stderr.</td></tr>
    <tr><td><code>--template &lt;FILE&gt;</code></td><td>Renderiza el fetch con un archivo de plantilla.</td></tr>
    <tr><td><code>--format &lt;STRING&gt;</code></td><td>Renderiza el fetch con una plantilla en línea.</td></tr>
    <tr><td><code>-h, --help</code></td><td>Imprime la ayuda.</td></tr>
    <tr><td><code>-V, --version</code></td><td>Imprime la versión.</td></tr>
  </tbody>
</table>

<h2>Modos de salida</h2>

<h3>Renderizado normal</h3>

<pre><code class="language-bash">xfetch
xfetch --layout right
xfetch --modules os,kernel,cpu,memory
xfetch --config ~/.config/xfetch/config.jsonc</code></pre>

<p>
  El renderizador lee la configuración, aplica el tema y los proveedores de
  configuración, recopila solo las sondas necesarias e imprime el diseño seleccionado.
</p>

<h3>JSON</h3>

<pre><code class="language-bash">xfetch --json
xfetch --json --benchmark
xfetch --json --modules os,kernel,cpu</code></pre>

<p>
  <code>--json</code> imprime un objeto con <code>schema_version: 1</code>. Nunca
  imprime secuencias de escape ANSI. <code>--benchmark</code> añade un arreglo <code>benchmark</code>
  cuando está presente.
</p>

<table>
  <thead>
    <tr><th>Campo</th><th>Tipo</th><th>Notas</th></tr>
  </thead>
  <tbody>
    <tr><td><code>schema_version</code></td><td>número</td><td>Actualmente <code>1</code>.</td></tr>
    <tr><td><code>name</code></td><td>cadena</td><td><code>xfetch</code>.</td></tr>
    <tr><td><code>version</code></td><td>cadena</td><td>Versión del binario.</td></tr>
    <tr><td><code>os</code>, <code>kernel</code>, <code>hostname</code>, <code>user</code></td><td>cadena</td><td>Identidad del sistema.</td></tr>
    <tr><td><code>shell</code>, <code>terminal</code>, <code>desktop</code></td><td>cadena</td><td>Información de la sesión.</td></tr>
    <tr><td><code>cpu</code></td><td>cadena</td><td>Modelo de CPU, núcleos y frecuencia.</td></tr>
    <tr><td><code>gpu</code></td><td>arreglo de cadenas</td><td>Una entrada por cada GPU detectada.</td></tr>
    <tr><td><code>memory</code>, <code>swap</code>, <code>battery</code>, <code>uptime</code></td><td>cadena</td><td>Valores con formato.</td></tr>
    <tr><td><code>disks</code></td><td>arreglo de cadenas</td><td>Filas de discos con formato.</td></tr>
    <tr><td><code>packages</code></td><td>cadena</td><td>Resumen combinado de paquetes.</td></tr>
    <tr><td><code>packages_breakdown</code></td><td>arreglo de objetos</td><td><code>{"manager": "...", "count": "..."}</code>.</td></tr>
    <tr><td><code>datetime</code>, <code>local_ip</code>, <code>local_ip_v6</code>, <code>public_ip</code></td><td>cadena</td><td>Valores de sesión/red.</td></tr>
    <tr><td><code>network_interfaces</code></td><td>cadena</td><td>Resumen de interfaces.</td></tr>
    <tr><td><code>cpu_temperature</code>, <code>cpu_power</code>, <code>cpu_vendor</code>, <code>cpu_microcode</code>, <code>cpu_topology</code>, <code>cpu_caches</code></td><td>cadena</td><td>Solo presente cuando el módulo extendido correspondiente está configurado (p. ej., <code>cpu:temp</code>, <code>cpu:vendor</code>, <code>cpu:caches</code>).</td></tr>
    <tr><td><code>virtualization</code>, <code>cgroup</code>, <code>disk_health</code>, <code>disk_io</code>, <code>disk_inodes</code>, <code>disk_partitions</code>, <code>disk_devices</code>, <code>power_supplies</code>, <code>sensors</code>, <code>firmware</code>, <code>memory_hardware</code>, <code>pci</code>, <code>displays</code></td><td>cadena</td><td>Solo presente cuando el módulo extendido correspondiente está configurado (p. ej., <code>cgroup</code>, <code>disk:partitions</code>, <code>pci</code>, <code>power_supplies</code>).</td></tr>
    <tr><td><code>interface_links</code>, <code>neighbors</code>, <code>dns_servers</code>, <code>wifi</code></td><td>cadena</td><td>Solo presente cuando el módulo de red correspondiente está configurado (p. ej., <code>interfaces:link</code>, <code>neighbors</code>, <code>dns</code>, <code>wifi</code>).</td></tr>
    <tr><td><code>plugins</code></td><td>objeto</td><td>Mapa de <code>plugin:&lt;name&gt;</code> a líneas de salida.</td></tr>
    <tr><td><code>benchmark</code></td><td>arreglo de cadenas</td><td>Solo con <code>--benchmark</code>.</td></tr>
  </tbody>
</table>

<h3>Valores específicos</h3>

<pre><code class="language-bash">xfetch --get os
xfetch --get os,cpu,memory
xfetch --get version,name
xfetch --json --get os,cpu</code></pre>

<p>
  <code>--get</code> sondea solo las claves solicitadas. Una sola clave imprime el valor
  sin procesar; varias claves imprimen líneas <code>key=value</code>, con los saltos de línea
  internos escapados como <code>\n</code>. Con <code>--json</code> la salida es un objeto:
</p>

<pre><code class="language-json">{
  "schema_version": 1,
  "values": {
    "cpu": "...",
    "os": "..."
  }
}</code></pre>

<p>
  Las claves admitidas son las claves de módulo de <code>--list-modules</code>, más
  <code>version</code> y <code>name</code>. Se aceptan patrones como
  <code>packages:pacman</code> y <code>plugin:&lt;name&gt;</code>.
  Las claves desconocidas fallan con código de salida 7.
</p>

<h3>Plantillas</h3>

<pre><code class="language-bash">xfetch --format 'os={{os}} kernel={{kernel}}'
xfetch --template ~/.config/xfetch/my.tmpl</code></pre>

<p>
  Las plantillas reemplazan <code>{{key}}</code> con el valor resuelto. Las claves desconocidas
  se renderizan como una cadena vacía. Los marcadores admitidos incluyen todas las claves de módulo,
  <code>packages:&lt;manager&gt;</code>, <code>plugin:&lt;name&gt;</code>,
  <code>palette</code>, <code>header</code>, <code>sep</code>,
  <code>name</code> y <code>version</code>. Los valores de lista como
  <code>gpu</code>, <code>disks</code>, <code>packages_breakdown</code> y
  <code>plugin:&lt;name&gt;</code> admiten bucles y <code>join</code>.
</p>

<table>
  <thead>
    <tr><th>Sintaxis</th><th>Significado</th></tr>
  </thead>
  <tbody>
    <tr><td><code>{{key}}</code></td><td>Valor o la lista unida por comas.</td></tr>
    <tr><td><code>{{key|upper}}</code>, <code>lower</code>, <code>trim</code></td><td>Transformaciones de texto.</td></tr>
    <tr><td><code>{{key|count}}</code></td><td>Longitud de la lista o del texto.</td></tr>
    <tr><td><code>{{key|join:" / "}}</code></td><td>Une una lista con un separador.</td></tr>
    <tr><td><code>{{key|default:"fallback"}}</code></td><td>Valor de respaldo cuando está vacío.</td></tr>
    <tr><td><code>{{#if key}}...{{else}}...{{/if}}</code></td><td>Bloque condicional.</td></tr>
    <tr><td><code>{{#unless key}}...{{/unless}}</code></td><td>Condicional invertido.</td></tr>
    <tr><td><code>{{#each list}}...{{this}}...{{/each}}</code></td><td>Bucle; <code>{{this}}</code> y <code>{{@index}}</code> están disponibles.</td></tr>
  </tbody>
</table>

<pre><code class="language-text">{{name}} {{version}}
{{#if kernel}}kernel: {{kernel}}{{/if}}
{{#each gpu}}gpu[{{@index}}]: {{this}}{{/each}}
{{#each disks}}{{this}}\n{{/each}}
plugins: {{#each plugin:banner}}{{this}}{{/each}}
</code></pre>

<p>
  <code>--get</code> no se puede combinar con <code>--template</code> ni con
  <code>--format</code>. <code>--json</code> no se puede combinar con
  <code>--template</code> ni con <code>--format</code>. <code>--get</code>,
  <code>--template</code> y <code>--format</code> solo se aplican al fetch predeterminado
  y no se pueden combinar con un subcomando ni con el modo demonio. La opción global
  <code>--json</code> la aceptan los subcomandos que admiten salida
  legible por máquina.
</p>

<h3>Otras salidas JSON</h3>

<table>
  <thead>
    <tr><th>Comando</th><th>Estructura</th></tr>
  </thead>
  <tbody>
    <tr><td><code>--list-layouts --json</code></td><td>Arreglo de nombres de diseño.</td></tr>
    <tr><td><code>modules --json</code>, <code>--list-modules --json</code></td><td>Arreglo de <code>{key, description, platforms}</code>.</td></tr>
    <tr><td><code>theme list --json</code></td><td><code>{schema_version, themes: [{name, path, version, source, installed_unix}]}</code>.</td></tr>
    <tr><td><code>theme search|info --json</code></td><td>Objetos de metadatos del registro.</td></tr>
    <tr><td><code>theme install --json</code></td><td><code>{schema_version, status, name, version, path}</code>.</td></tr>
    <tr><td><code>theme update --json</code></td><td><code>{schema_version, check, themes: [{name, installed, available, update_available, status?}]}</code>.</td></tr>
    <tr><td><code>theme set|remove|export --json</code></td><td><code>{schema_version, status, theme, path?}</code>.</td></tr>
    <tr><td><code>logo list --json</code></td><td><code>{schema_version, logos: [{id, file, aliases}]}</code>.</td></tr>
    <tr><td><code>logo preview --json</code></td><td><code>{schema_version, id, file, aliases, art}</code>.</td></tr>
    <tr><td><code>addon &lt;kind&gt; list --json</code></td><td><code>{schema_version, kind, addons: [...]}</code>.</td></tr>
    <tr><td><code>addon &lt;kind&gt; info &lt;name&gt; --json</code></td><td>Objeto de complemento aplanado con <code>schema_version</code>.</td></tr>
    <tr><td><code>addon &lt;kind&gt; install --json</code></td><td><code>{schema_version, status, kind, name, path, source}</code> o un arreglo <code>installed</code> con <code>--all</code>.</td></tr>
    <tr><td><code>addon &lt;kind&gt; rollback|remove --json</code></td><td><code>{schema_version, status, kind, name}</code>.</td></tr>
    <tr><td><code>addon &lt;kind&gt; update --check --json</code></td><td><code>{schema_version, kind, checks: [...]}</code>.</td></tr>
    <tr><td><code>run &lt;name&gt; --json</code></td><td><code>{schema_version, command, args, lines}</code>.</td></tr>
    <tr><td><code>update --check --json</code></td><td><code>{schema_version, status, current, latest, method?, command?, path?, update_available}</code>.</td></tr>
    <tr><td><code>update --rollback --json</code></td><td><code>{schema_version, status: "rolled-back", path}</code>.</td></tr>
    <tr><td><code>doctor --json</code></td><td><code>{schema_version, version, platform, checks, fixes}</code>.</td></tr>
    <tr><td><code>config print --json</code></td><td>Objeto de configuración resuelta.</td></tr>
    <tr><td><code>config get --json</code></td><td>El valor JSON sin procesar.</td></tr>
    <tr><td><code>config set|unset|reset|edit --json</code></td><td>Objeto de estado con <code>path</code>, <code>key</code>/<code>status</code> y <code>safety_backup</code> opcional.</td></tr>
    <tr><td><code>config backups --json</code></td><td><code>{schema_version, backups: [{path, created_unix, created_utc, files, missing, size, compressed}]}</code>.</td></tr>
    <tr><td><code>config prune --json</code></td><td><code>{schema_version, kept, deleted, dry_run}</code>.</td></tr>
    <tr><td><code>--clean-cache --json</code></td><td><code>{"cleaned": true}</code>.</td></tr>
    <tr><td><code>--backup --json</code>, <code>config backup --json</code></td><td><code>{schema_version, path, files, missing, warnings, with_addons, compressed, encrypted}</code>.</td></tr>
    <tr><td><code>--restore --json</code>, <code>config restore --json</code></td><td><code>{schema_version, backup, dry_run, root, restored, missing, safety_backup, validation}</code>.</td></tr>
    <tr><td><code>--daemon-stop --json</code>, <code>--daemon-live-stop --json</code></td><td><code>{"stopped": bool}</code>.</td></tr>
    <tr><td><code>--gen-config --json</code></td><td><code>{"path": "..."}</code>.</td></tr>
    <tr><td><code>schema</code></td><td>Objeto JSON Schema (o un mapa para <code>all</code>).</td></tr>
    <tr><td><code>self-uninstall --json</code></td><td><code>{schema_version, status, purged, removed}</code>.</td></tr>
  </tbody>
</table>

<h2>Sobrescrituras en tiempo de ejecución</h2>

<table>
  <thead>
    <tr><th>Opción</th><th>Efecto</th></tr>
  </thead>
  <tbody>
    <tr><td><code>--layout &lt;NAME&gt;</code></td><td>Sustituye <code>layout</code>. Se valida con <code>--list-layouts</code>.</td></tr>
    <tr><td><code>--theme &lt;NAME&gt;</code></td><td>Selecciona el tema antes de la fusión de archivo/tema. El tema debe existir.</td></tr>
    <tr><td><code>--modules &lt;LIST&gt;</code>, <code>--only &lt;LIST&gt;</code></td><td>Sustituye la lista de módulos renderizada. Separada por comas; esta sobrescritura no admite grupos.</td></tr>
    <tr><td><code>--color</code>, <code>--no-color</code></td><td>Controla la salida ANSI. Las imágenes no se ven afectadas.</td></tr>
    <tr><td><code>--offline</code></td><td>Desactiva IP pública, catálogos, actualizaciones, descarga de logos e instalaciones remotas de complementos. Las instalaciones locales de complementos siguen funcionando.</td></tr>
    <tr><td><code>--no-cache</code></td><td>Omite la caché de paquetes/IP pública.</td></tr>
  </tbody>
</table>

<p>Precedencia, de mayor a menor:</p>

<ol>
  <li>Sobrescrituras de la CLI (<code>--layout</code>, <code>--modules</code>, <code>--no-color</code>, <code>--offline</code>, <code>--no-cache</code>)</li>
  <li>Proveedores de configuración (extensiones)</li>
  <li>Tema</li>
  <li>Archivo de configuración</li>
  <li>Valores predeterminados integrados</li>
</ol>

<p>
  <code>--theme</code> se aplica antes de la fusión del tema, de modo que el tema seleccionado es
  el que participa. <code>--color auto</code> elimina las secuencias ANSI cuando stdout no
  es una TTY; <code>always</code> las conserva, <code>never</code> y
  <code>--no-color</code> las eliminan.
</p>

<h2 id="interactive-tui">TUI interactiva</h2>

<p>
  <code>xfetch --tui</code> abre un editor a pantalla completa. El panel superior previsualiza el
  fetch configurado; el panel inferior lo edita. Solo acepta un
  <code>--config &lt;PATH&gt;</code> opcional y requiere una terminal interactiva.
  Los cambios sin guardar se marcan en el título (<code>[modified]</code>) y al salir
  o volver desde un contexto de recurso con cambios pendientes se pide confirmación.
</p>

<table>
  <thead>
    <tr><th>Tecla</th><th>Acción</th></tr>
  </thead>
  <tbody>
    <tr><td><code>↑</code>/<code>↓</code>, <code>k</code>/<code>j</code></td><td>Mueve la selección.</td></tr>
    <tr><td><code>PgUp</code>/<code>PgDn</code>, <code>Home</code>/<code>End</code></td><td>Avanza por páginas o salta a la primera/última fila.</td></tr>
    <tr><td><code>←</code>/<code>→</code>, <code>space</code></td><td>Cambia un valor, activa o desactiva un módulo/complemento/gancho o se desplaza entre opciones.</td></tr>
    <tr><td><code>enter</code></td><td>Abre un submenú, edita el campo seleccionado, abre los ganchos de la capa o ejecuta <code>describe</code> para un comando.</td></tr>
    <tr><td><code>/</code></td><td>Filtra la lista actual; <code>enter</code> aplica, <code>esc</code> limpia, <code>backspace</code> edita.</td></tr>
    <tr><td><code>:</code> o <code>Ctrl-P</code></td><td>Abre la paleta de comandos (guardar, actualizar, preview_addons, ir a cualquier menú, ayuda, salir).</td></tr>
    <tr><td><code>?</code></td><td>Muestra u oculta la capa con el mapa completo de teclas.</td></tr>
    <tr><td><code>J</code>/<code>K</code></td><td>Mueve el módulo seleccionado hacia abajo/arriba.</td></tr>
    <tr><td><code>g</code></td><td>Crea un grupo de módulos; <code>enter</code> lo renombra y <code>e</code> lo edita.</td></tr>
    <tr><td><code>i</code>/<code>o</code></td><td>Indenta un módulo dentro de un grupo o lo saca/deshace el grupo.</td></tr>
    <tr><td><code>h</code></td><td>Activa o desactiva el módulo seleccionado en <code>share_hide</code>.</td></tr>
    <tr><td><code>e</code></td><td>Edita las opciones de la extensión seleccionada.</td></tr>
    <tr><td><code>d</code></td><td>Ejecuta <code>describe</code> para el comando o la capa seleccionados sin ejecutarlos.</td></tr>
    <tr><td><code>s</code></td><td>Guarda la configuración o ruta actual con el editor que preserva JSONC.</td></tr>
    <tr><td><code>r</code></td><td>Vuelve a sondear el sistema, omitiendo la caché de Info en disco.</td></tr>
    <tr><td><code>esc</code> (y <code>←</code> en las listas)</td><td>Limpia un filtro activo, retrocede un nivel o vuelve a la configuración principal/sale. En las filas de detalle, <code>←</code>/<code>→</code> recorren los valores.</td></tr>
    <tr><td><code>q</code> / <code>Ctrl-C</code></td><td>Sale; pregunta antes de descartar cambios sin guardar (<code>y</code>/<code>q</code>/<code>enter</code> descartan, <code>s</code> guarda, <code>n</code>/<code>esc</code> cancelan).</td></tr>
  </tbody>
</table>

<p>
  El editor admite movimiento del cursor (<code>←/→</code>, <code>Home/End</code>,
  <code>Ctrl-A/E</code>), <code>Backspace</code>/<code>Delete</code>,
  <code>Ctrl-U</code>/<code>Ctrl-W</code>, deshacer/rehacer (<code>Ctrl-Z/Ctrl-Y</code>)
  y pegado entre corchetes (bracketed paste). El texto multilínea pegado se aplana a espacios para que
  los argumentos JSON se puedan pegar sin enviar el editor.
</p>

<p>
  Opciones editables: <code>layout</code>, <code>theme</code> (incluido el ciclo
  hasta volver a ninguno), <code>show_keys</code>, <code>show_colors</code>,
  <code>preview_addons</code>, visibilidad y orden de los módulos (incluidas
  las filas <code>plugin:&lt;name&gt;</code> marcadas como <code>[plugin]</code>, sincronizadas con
  la activación del plugin), grupos, <code>share_hide</code>, logos
  (<code>logo_path</code>, <code>ascii</code>, dimensiones, gap, padding, tipo,
  transferencia/bandera de kitty, <code>logo_color</code>, <code>logo_colors</code>),
  <code>custom_x</code>, <code>palette_style</code>, <code>key_width</code>,
  <code>footer_text</code>, <code>os_wsl_style</code>, <code>header_icons</code>,
  opciones de daemon/daemon en vivo (<code>daemon_min_rows</code>,
  <code>daemon_live_refresh</code>, <code>daemon_live_modules</code>,
  <code>daemon_live_reload</code>), opciones de caché/IP, activación y opciones de
  plugin/efecto/extensión (incluido <code>logo_animation.frames_path</code>),
  ganchos/args/timeout de capa, y por módulo
  <code>labels</code>/<code>icons</code>/<code>colors</code>/<code>formats</code>.
  Los valores JSON o numéricos no válidos se rechazan antes de que cambie el borrador.
</p>

<p>
  La vista previa renderiza el fetch principal usando el logo configurado real: archivos
  ASCII, imágenes raster (vista previa en medios bloques, respetando las dimensiones del logo), el
  primer fotograma de animación de <code>logo_animation.frames_path</code>, o el
  arte ASCII predeterminado cuando no hay ningún logo configurado. Los archivos de logo ausentes muestran un
  marcador de posición claro. <code>preview_addons</code> ejecuta opcionalmente plugins de información;
  los proveedores de configuración, efectos, animaciones de logo y demonios permanecen desactivados en la
  vista previa y nunca se inician implícitamente. Las extensiones que implementan la
  API de recursos exponen sus subconfiguraciones en <strong>Extensiones</strong>;
  al abrir una se edita ese JSONC en un contexto aislado y <code>esc</code>
  vuelve a la configuración principal. El submenú <strong>Comandos</strong> enumera los
  complementos de comandos instalados; <code>enter</code>/<code>d</code> solo ejecuta su
  operación <code>describe</code>. <strong>Capas</strong> abre un editor de detalle
  para los ganchos <code>pre_fetch</code>/<code>post_render</code>, <code>args</code>
  y <code>timeout_secs</code>; los ganchos de capa nunca se ejecutan en la vista previa.
</p>

<p>
  El editor carga el archivo JSONC cuando existe y lo crea al guardar cuando
  no existe. Las ediciones de escalares preservan los comentarios y los campos desconocidos; las ediciones de arreglos
  tienen en cuenta los tokens y conservan los comentarios fuera de un arreglo reemplazado. Un guardado sin cambios no
  reescribe el archivo. La caché de vistas previas conserva los datos sondeados cuando los módulos se
  reordenan o desactivan, vuelve a sondear cuando se activa un nuevo módulo y almacena en caché
  las imágenes de logo decodificadas.
</p>

<h2>Comandos</h2>

<table>
  <thead>
    <tr><th>Comando</th><th>Propósito</th></tr>
  </thead>
  <tbody>
    <tr><td><code>plugin</code> (alias <code>plugins</code>)</td><td>Gestiona plugins. Consulte <a href="PLUGINS.md">PLUGINS.md</a>.</td></tr>
    <tr><td><code>effects</code> (alias <code>effect</code>)</td><td>Gestiona efectos de introducción. Consulte <a href="EFFECTS.md">EFFECTS.md</a>.</td></tr>
    <tr><td><code>extension</code> (alias <code>extensions</code>)</td><td>Gestiona proveedores de configuración. Consulte <a href="EXTENSIONS.md">EXTENSIONS.md</a>.</td></tr>
    <tr><td><code>addon &lt;kind&gt; &lt;action&gt;</code></td><td>Comando unificado de complementos. <code>kind</code> es <code>plugin</code>, <code>effect</code>, <code>extension</code>, <code>command</code> o <code>layer</code>.</td></tr>
    <tr><td><code>command</code> (alias <code>commands</code>)</td><td>Gestiona complementos de comandos de la CLI: install, update, rollback, list, info, search y remove.</td></tr>
    <tr><td><code>layer</code> (alias <code>layers</code>, <code>capas</code>)</td><td>Gestiona capas: funcionalidades completas que añaden comandos de nivel superior y ganchos de fetch. Consulte <a href="LAYERS.md">LAYERS.md</a>.</td></tr>
    <tr><td><code>run &lt;name&gt; [--] &lt;args&gt;</code></td><td>Ejecuta un complemento de comando instalado. <code>--render</code> usa el diseño y el logo principales.</td></tr>
    <tr><td><code>&lt;layer&gt; [args...]</code></td><td>Ejecuta una capa instalada directamente. Los comandos de nivel superior desconocidos se resuelven como capas.</td></tr>
    <tr><td><code>theme</code></td><td>Busca, instala, actualiza, enumera, establece, elimina o exporta temas. Consulte <a href="THEMES.md">THEMES.md</a>.</td></tr>
    <tr><td><code>logo</code></td><td>Enumera y previsualiza logos del catálogo de logos ASCII.</td></tr>
    <tr><td><code>install &lt;name&gt;</code></td><td>Instala una capa opcional de tiempo de ejecución (por ejemplo, <code>wasm</code>). Alias de <code>layer install</code>.</td></tr>
    <tr><td><code>wasm</code> (capa)</td><td>Disponible tras instalar la capa opcional de tiempo de ejecución <code>wasm</code>. Consulte <a href="WASM.md">WASM.md</a>.</td></tr>
    <tr><td><code>update</code></td><td>Comprueba e instala una versión más reciente.</td></tr>
    <tr><td><code>doctor</code></td><td>Diagnostica la instalación, la configuración, la terminal y los complementos. Admite <code>--fix</code>, <code>--bench</code> y <code>--image</code>.</td></tr>
    <tr><td><code>modules</code></td><td>Enumera las claves de módulo (mismo registro que <code>--list-modules</code>).</td></tr>
    <tr><td><code>config</code></td><td>Valida, imprime, lee, establece, respalda o restaura valores de configuración.</td></tr>
    <tr><td><code>completions &lt;shell&gt;</code></td><td>Genera el autocompletado del shell.</td></tr>
    <tr><td><code>man</code></td><td>Renderiza la página de manual.</td></tr>
    <tr><td><code>schema</code></td><td>Imprime el JSON Schema de las salidas legibles por máquina de la CLI.</td></tr>
    <tr><td><code>paths</code></td><td>Imprime las rutas resueltas de configuración, complementos, caché, respaldos y datos.</td></tr>
    <tr><td><code>env</code></td><td>Imprime el contexto de compilación, plataforma, entorno, ajustes y rutas.</td></tr>
    <tr><td><code>build-info</code></td><td>Imprime la versión, el objetivo (target), el perfil y las funcionalidades habilitadas.</td></tr>
    <tr><td><code>self-uninstall</code></td><td>Elimina el binario y, opcionalmente, su configuración, caché y datos.</td></tr>
  </tbody>
</table>

<h2>Comandos de complementos (addons)</h2>

<p>
  Las familias <code>plugin</code>, <code>effects</code>, <code>extension</code>,
  <code>command</code> y <code>layer</code> aceptan las mismas
  acciones de gestión. La forma unificada es equivalente:
</p>

<pre><code class="language-bash">xfetch addon plugin install banner
xfetch addon effect install decrypt
xfetch addon extension install config-roulette
xfetch addon command install github
xfetch addon layer install demo
xfetch command install github
xfetch layer install demo
xfetch plugin install banner
xfetch effects install decrypt
xfetch extension install config-roulette</code></pre>

<table>
  <thead>
    <tr><th>Acción</th><th>Uso</th><th>Notas</th></tr>
  </thead>
  <tbody>
    <tr><td><code>install</code></td><td><code>install [PATH] [--repo &lt;URL&gt;] [--sha256 &lt;HEX&gt;] [--name &lt;NAME&gt;] [--manifest &lt;FILE&gt;] [--all] [--force] [--prebuilt] [--source]</code></td><td>Instala desde un nombre de catálogo, un directorio local, un repositorio, un artefacto guest directo o una URL. Los nombres remotos de catálogo descargan el artefacto precompilado publicado; <code>--source</code> compila desde el código fuente y <code>--prebuilt</code> se niega a recurrir a una compilación. <code>--all</code> continúa tras los errores individuales e imprime el resumen de instalados/no instalados.</td></tr>
    <tr><td><code>update</code></td><td><code>update [NAME] [--all] [--check] [--force] [--prebuilt] [--source]</code></td><td>Actualiza usando el método registrado en el recibo de instalación, o lo sustituye con <code>--prebuilt</code> (descarga el artefacto publicado) o <code>--source</code> (recompila desde el código fuente registrado); conserva <code>.bak</code> para la reversión.</td></tr>
    <tr><td><code>rollback</code></td><td><code>rollback &lt;NAME&gt;</code></td><td>Restaura el artefacto y el recibo anteriores.</td></tr>
    <tr><td><code>list</code></td><td><code>list [--verbose]</code></td><td>Enumera los complementos instalados. <code>--verbose</code> añade capacidades y límites.</td></tr>
    <tr><td><code>info</code></td><td><code>info &lt;NAME&gt;</code></td><td>Muestra metadatos, capacidades, límites y el fragmento de configuración.</td></tr>
    <tr><td><code>search</code></td><td><code>search [QUERY]</code> (alias <code>available</code>)</td><td>Busca en el catálogo; omita la consulta para enumerarlo todo.</td></tr>
    <tr><td><code>remove</code></td><td><code>remove &lt;NAME&gt;</code></td><td>Elimina el artefacto y el recibo instalados.</td></tr>
  </tbody>
</table>

<p>
  <code>--json</code> se admite en todas las acciones de complementos: <code>install</code>
  devuelve el nombre y la ruta instalados (o una lista con <code>--all</code>),
  <code>rollback</code> y <code>remove</code> devuelven un objeto de estado,
  <code>list</code> e <code>info</code> devuelven metadatos, <code>search</code>
  devuelve el catálogo y <code>update --check</code> devuelve comprobaciones de versión.
</p>

<h3>JSON de complementos</h3>

<pre><code class="language-json">{
  "schema_version": 1,
  "kind": "plugin",
  "addons": [
    {
      "kind": "plugin",
      "name": "banner",
      "path": "/home/user/.config/xfetch/plugins/xfetch-plugin-banner",
      "runtime": "native",
      "manifest_kind": "plugin",
      "version": "0.2.0",
      "description": "...",
      "enabled": true,
      "capabilities": ["..."],
      "limits": "...",
      "config": ["..."],
      "manifest_source": null,
      "installed_source": "catalog"
    }
  ]
}</code></pre>

<p>
  <code>info --json</code> imprime los mismos campos aplanados con
  <code>schema_version</code>. <code>install --json</code> imprime
  <code>{schema_version, status, kind, name, path, source}</code> (o un
  arreglo <code>installed</code> con <code>--all</code>). <code>rollback --json</code>
  y <code>remove --json</code> imprimen <code>{schema_version, status, kind, name}</code>.
  <code>update --check --json</code> imprime:
</p>

<pre><code class="language-json">{
  "schema_version": 1,
  "kind": "plugin",
  "checks": [
    {
      "name": "banner",
      "installed": "0.2.0",
      "available": "0.2.1",
      "update_available": true,
      "compatible": true,
      "min_xfetch_version": null
    }
  ]
}</code></pre>

<h2>Complementos de comandos</h2>

<p>
  Los complementos de comandos exponen comandos adicionales de la CLI. Se instalan y actualizan como
  las demás familias de complementos, pero se ejecutan bajo demanda:
</p>

<pre><code class="language-bash">xfetch command install github
xfetch command list
xfetch command info github
xfetch command update --all --check
xfetch command update github
xfetch command rollback github
xfetch command remove github

xfetch run github -- rust-lang/rust
xfetch run github -- https://github.com/rust-lang/rust
xfetch --json run github -- rust-lang/rust
xfetch --layout right run github --render -- rust-lang/rust</code></pre>

<p>
  El comando recibe argumentos posicionales y devuelve texto plano, un campo
  por línea. El núcleo imprime el texto tal cual de forma predeterminada; <code>--render</code>
  pasa las líneas por el diseño y el logo configurados. <code>--json</code>
  envuelve la salida como
  <code>{schema_version, command, args, lines}</code>.
</p>

<p>
  Los complementos de comandos oficiales se encuentran en
  <code>https://github.com/xfetch-cli/commands</code>. El catálogo está en
  <code>.../main/index.json</code> (<code>XFETCH_COMMAND_INDEX</code> lo sustituye);
  <code>XFETCH_COMMAND_REPO</code> sustituye el repositorio de instalación y
  <code>XFETCH_COMMAND_DEV_DIR</code> añade un directorio de desarrollo.
  <code>--offline</code> bloquea el catálogo y las instalaciones remotas.
</p>

<p>
  Los complementos de comandos Wasm usan el mundo <code>command</code> en
  <code>xfetch:runtime@0.1.0</code>; la solicitud es JSON y la respuesta es
  texto plano. Los comandos nativos pueden leer argv y/o la solicitud JSON por stdin.
  Consulte la guía <a href="WASM.md">WASM</a> y la API
  <code>command-sdk.md</code>.
</p>

<h2>Capas</h2>

<p>
  Las capas son funcionalidades completas que se instalan como
  <code>xfetch-layer-&lt;name&gt;</code> y se invocan directamente como
  <code>xfetch &lt;name&gt; [args...]</code>. Un nombre simple se resuelve mediante
  el <a href="https://github.com/xfetch-layers/catalog">catálogo de enrutamiento de xfetch-layers</a>
  ordenado, con <code>dev</code> primero; <code>--repo</code>
  omite el enrutamiento. Cada capa tiene su propia ayuda: <code>xfetch &lt;layer&gt;
  --help</code> se pasa a la capa. Una capa devuelve una respuesta JSON
  con <code>exit_code</code>, <code>stdout</code>, <code>stderr</code> y una
  bandera <code>render</code> opcional. Con <code>--json</code>, el núcleo envuelve
  el resultado como
  <code>{schema_version, layer, args, exit_code, stdout, stderr, render}</code>,
  y propaga un código de salida distinto de cero de la capa. <code>layer info --json</code>
  añade un objeto <code>describe</code> con los comandos y
  ganchos anunciados por la capa. Las opciones globales deben ir antes del nombre de la capa; las opciones posteriores pertenecen
  a la capa.
</p>

<pre><code class="language-bash">xfetch layer install git-context
xfetch layer install git-context --repo https://github.com/xfetch-layers/dev.git
xfetch layer list
xfetch layer info git-context
xfetch layer search git
xfetch layer remove git-context

xfetch demo -- hello
xfetch --json demo hello
xfetch --layout right demo -- hello</code></pre>

<p>
  Las capas también pueden engancharse al flujo de fetch. La lista de configuración <code>layers</code>
  selecciona la capa y los ganchos que puede ejecutar:
</p>

<pre><code class="language-jsonc">"layers": [
  {
    "layer": "demo",
    "hooks": ["pre_fetch", "post_render"],
    "args": { "mode": "compact" },
    "timeout_secs": 10
  }
]</code></pre>

<p>
  <code>pre_fetch</code> sustituye la configuración resuelta antes de las sondas y del
  renderizado; <code>post_render</code> sustituye las líneas de contenido renderizadas
  antes de los efectos y de la impresión. Los errores de los ganchos se notifican y se omiten. Consulte
  <a href="LAYERS.md">LAYERS.md</a> para ver el protocolo y el mundo
  <code>layer</code> de wasm.
</p>

<h2>Comandos de temas y logos</h2>

<h3>Registro de temas</h3>

<pre><code class="language-bash">xfetch theme search dark
xfetch theme info nord
xfetch theme install nord
xfetch theme install nord --force
xfetch theme update nord
xfetch theme update --all --check
xfetch theme list
xfetch theme list --json
xfetch theme set dracula
xfetch theme remove dracula
xfetch theme export my-theme
xfetch --theme dracula</code></pre>

<p>
  <code>theme search</code>, <code>theme info</code>, <code>theme install</code>
  y <code>theme update</code> usan el registro en
  <code>https://raw.githubusercontent.com/xfetch-cli/themes/main/index.json</code>.
  Sustitúyalo con <code>XFETCH_THEME_INDEX</code>. Los temas instalados escriben un
  archivo lateral <code>.&lt;name&gt;.xfetch-meta.json</code> con la versión instalada
  y el origen; <code>theme list</code> incluye esos metadatos.
  <code>theme update --check</code> sale con código 1 cuando hay una actualización disponible.
  <code>--offline</code> bloquea el acceso al registro.
</p>

<p>
  <code>theme list --json</code> imprime un arreglo <code>themes</code> con
  <code>{name, path, version, source, installed_unix}</code>.
  <code>theme search --json</code> y <code>theme info --json</code> devuelven
  metadatos del registro. <code>theme install --json</code> devuelve
  <code>{schema_version, status, name, version, path}</code>.
  <code>theme update --json</code> devuelve una lista por tema
  <code>{name, installed, available, update_available, status}</code>.
</p>

<h3>Catálogo de logos</h3>

<pre><code class="language-bash">xfetch logo list
xfetch logo list linux
xfetch logo list --json
xfetch logo preview arch
xfetch logo preview arch --json</code></pre>

<p>
  Los logos provienen de
  <code>https://raw.githubusercontent.com/xfetch-cli/logos/main</code>
  (<code>XFETCH_LOGOS_URL</code> sustituye la URL base). <code>logo list</code>
  filtra por id, alias o archivo; <code>logo preview</code> imprime el
  arte ASCII validado. <code>--json</code> devuelve
  <code>{schema_version, logos:[{id,file,aliases}]}</code> para las listas y
  <code>{schema_version, id, file, aliases, art}</code> para una vista previa.
  <code>--offline</code> bloquea el acceso al catálogo.
</p>

<h2>Comandos de WebAssembly (capa opcional)</h2>

<p>
  Estos comandos los proporciona la capa opcional de tiempo de ejecución <code>wasm</code>
  que se instala con <code>xfetch install wasm</code>. El binario del núcleo no
  enlaza el runtime de wasm; sin la capa, el comando <code>wasm</code> no está
  disponible y los complementos wasm muestran una indicación de instalación.
</p>

<pre><code class="language-bash">xfetch wasm inspect ./plugin.wasm
xfetch wasm inspect ./plugin.wasm --json
xfetch wasm run ./plugin.wasm --request '{"version":1,"kind":"info_provider"}'
xfetch wasm run ./plugin.wasm --request-file req.json --timeout 2 --kind effect
xfetch wasm wit</code></pre>

<table>
  <thead>
    <tr><th>Acción</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr><td><code>inspect &lt;FILE&gt;</code></td><td>Informa el tipo, el manifiesto, las capacidades y los límites sin ejecutar. La opción global <code>--json</code> cambia a JSON.</td></tr>
    <tr><td><code>run &lt;FILE&gt;</code></td><td>Ejecuta un guest con una solicitud JSON sin procesar. Opciones: <code>--request</code>, <code>--request-file</code>, <code>--timeout</code>, <code>--kind plugin|effect|extension</code>.</td></tr>
    <tr><td><code>wit</code></td><td>Imprime el paquete WIT canónico.</td></tr>
  </tbody>
</table>

<h2>Comando de actualización</h2>

<pre><code class="language-bash">xfetch update --check
xfetch update --check --json
xfetch update
xfetch update --prebuilt
xfetch update --prebuilt --bin-dir ~/.local/bin
xfetch update --rollback
xfetch update --rollback --bin-dir ~/.local/bin</code></pre>

<table>
  <thead>
    <tr><th>Opción</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr><td><code>--check</code></td><td>Solo informa; sale con código 1 cuando existe una versión más reciente.</td></tr>
    <tr><td><code>--prebuilt</code></td><td>Instala la versión precompilada en su lugar (Unix y Windows).</td></tr>
    <tr><td><code>--bin-dir &lt;DIR&gt;</code></td><td>Directorio que contiene el binario que se va a reemplazar (con <code>--prebuilt</code>).</td></tr>
    <tr><td><code>-y, --yes</code></td><td>Asume sí en las preguntas.</td></tr>
    <tr><td><code>--rollback</code></td><td>Restaura el binario anterior desde <code>xfetch.bak</code>/<code>xfetch.exe.bak</code>.</td></tr>
  </tbody>
</table>

<p>
  <code>--json</code> requiere <code>--check</code> para las comprobaciones de actualización; también
  funciona con <code>--rollback</code>. Las instalaciones gestionadas por gestores de paquetes (Homebrew, cargo,
  winget, AUR) se delegan a su gestor de paquetes en lugar de reemplazar el
  binario.
</p>

<pre><code class="language-json">{
  "schema_version": 1,
  "status": "update-available",
  "current": "1.0.6",
  "latest": "1.0.7",
  "method": "prebuilt",
  "command": "xfetch update --prebuilt",
  "update_available": true
}</code></pre>

<h2>Comando doctor</h2>

<pre><code class="language-bash">xfetch doctor
xfetch doctor --json
xfetch doctor --network
xfetch doctor --json --network
xfetch doctor --fix
xfetch doctor --fix --json
xfetch doctor --bench
xfetch doctor --bench --json
xfetch doctor --image</code></pre>

<p>
  <code>doctor</code> comprueba el binario, el archivo de configuración, el tema, el diseño, el tamaño de la terminal,
  el protocolo de imágenes, la geometría de ancho/gap del logo, los directorios de complementos, los recibos de
  instalación y la caché. <code>--network</code> comprueba además los catálogos y
  la API de actualizaciones. Sale con código 1 cuando falla alguna comprobación. <code>--quiet</code> oculta
  las comprobaciones correctas. <code>--fix</code> aplica correcciones seguras: genera una
  configuración ausente y elimina un archivo de caché no válido. <code>--bench</code> ejecuta
  el benchmark de recopilación de información y lo incluye en el informe.
  <code>--image</code> imprime una vista previa del logo/imagen configurados cuando
  stdout es una terminal. Las correcciones aplicadas y las líneas de benchmark se incluyen en la salida
  JSON.
</p>

<pre><code class="language-json">{
  "schema_version": 1,
  "version": "1.0.7",
  "platform": {
    "os": "linux",
    "arch": "x86_64",
    "family": "unix",
    "details": [{"name": "Distribution", "value": "Arch Linux"}]
  },
  "checks": [
    {
      "category": "config",
      "name": "file",
      "status": "ok",
      "detail": "/home/user/.config/xfetch/config.jsonc"
    }
  ],
  "fixes": []
}</code></pre>

<p><code>status</code> es <code>ok</code>, <code>warn</code> o <code>fail</code>.</p>

<h2>Comando de módulos</h2>

<pre><code class="language-bash">xfetch --list-modules
xfetch modules
xfetch modules --json</code></pre>

<p>
  El registro incluye claves simples (<code>os</code>, <code>cpu</code>,
  <code>memory</code>, ...), patrones (<code>packages:&lt;manager&gt;</code>,
  <code>plugin:&lt;name&gt;</code>) y claves de presentación
  (<code>palette</code>, <code>header</code>, <code>sep</code>).
</p>

<pre><code class="language-json">[
  {
    "key": "os",
    "description": "Operating system name and architecture",
    "platforms": "all"
  }
]</code></pre>

<h2>Comandos de configuración</h2>

<pre><code class="language-bash">xfetch config validate
xfetch config print
xfetch config print --raw
xfetch config print --json
xfetch config get layout
xfetch config get colors.cpu
xfetch config set layout right
xfetch config set modules.1 kernel
xfetch config set colors.cpu red
xfetch config unset colors.cpu
xfetch config reset --yes
xfetch config edit
xfetch config backups
xfetch config prune --keep 5
xfetch --config ./config.jsonc config set theme dracula</code></pre>

<table>
  <thead>
    <tr><th>Acción</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr><td><code>validate</code></td><td>Analiza JSONC de forma estricta, valida el esquema y comprueba que el tema referenciado existe.</td></tr>
    <tr><td><code>print</code></td><td>Imprime la configuración resuelta tras aplicar los valores predeterminados, el tema, los proveedores y las sobrescrituras de la CLI. <code>--raw</code> imprime en su lugar el archivo almacenado.</td></tr>
    <tr><td><code>get &lt;KEY&gt;</code></td><td>Lee una ruta de clave con puntos. Se admiten índices de arreglo como <code>modules.0</code>.</td></tr>
    <tr><td><code>set &lt;KEY&gt; &lt;VALUE&gt;</code></td><td>Establece un valor. Se admiten rutas con puntos e índices de arreglo. Los valores anidados existentes se reemplazan en el lugar, preservando los comentarios circundantes; los valores ausentes recurren a una reescritura semántica. El resultado se valida antes de escribir.</td></tr>
    <tr><td><code>unset &lt;KEY&gt;</code></td><td>Elimina una clave de objeto o un elemento de arreglo. Las claves de nivel superior preservan el resto del archivo; las eliminaciones anidadas pueden reescribirlo.</td></tr>
    <tr><td><code>reset</code></td><td>Escribe los valores predeterminados integrados tras un respaldo de seguridad. Requiere <code>--yes</code> en ejecuciones no interactivas.</td></tr>
    <tr><td><code>edit</code></td><td>Abre la configuración en <code>$VISUAL</code> o <code>$EDITOR</code> tras un respaldo de seguridad y luego la valida.</td></tr>
    <tr><td><code>backups</code></td><td>Enumera los respaldos guardados con marcas de tiempo, recuentos de archivos y tamaños.</td></tr>
    <tr><td><code>prune</code></td><td>Elimina los respaldos normales antiguos y conserva los N más recientes. Los respaldos de seguridad se preservan. <code>--dry-run</code> solo los enumera.</td></tr>
  </tbody>
</table>

<p>
  <code>config set --json</code>, <code>config unset --json</code>,
  <code>config reset --json</code> y <code>config edit --json</code> imprimen
  objetos de estado. <code>config get --json</code> imprime el valor JSON sin procesar.
  <code>config backups --json</code> y <code>config prune --json</code> devuelven
  metadatos de respaldo estructurados.
</p>

<h2>Respaldo y restauración</h2>

<p>
  <code>xfetch --backup</code> toma una instantánea de la configuración en uso. El
  respaldo se adapta a la instalación realizada:
</p>

<ul>
  <li>El archivo de configuración principal.</li>
  <li>Temas activos de la configuración principal y de cada configuración de ruta, de forma recursiva.</li>
  <li>Para <code>config-roulette</code> (y cualquier proveedor con un
  argumento <code>routes</code>): el archivo de rutas y cada configuración de ruta
  referenciada.</li>
  <li>Rutas anidadas de proveedores, hasta una profundidad segura.</li>
  <li>Otros argumentos de proveedores que parezcan rutas de archivo locales y existan.</li>
  <li>Recursos de logo/ASCII referenciados.</li>
  <li>Con <code>--with-addons</code>: artefactos de complementos instalados, manifiestos
  sidecar y recibos de instalación.</li>
  <li>Una instantánea de la configuración resuelta, archivos ausentes y advertencias de análisis.</li>
</ul>

<pre><code class="language-bash"># Atajos
xfetch --backup
xfetch --restore

# Comandos explícitos
xfetch config backup
xfetch config backup --output ~/backups
xfetch config backup --output ~/backups/my-config.json
xfetch config backup --with-addons
xfetch config backup --compress
xfetch config backup --encrypt --passphrase-file ~/.config/xfetch/backup.pass
xfetch config restore
xfetch config restore --from ~/backups/my-config.json
xfetch config restore --from ~/backups --dry-run
xfetch config restore --root ~/restored
xfetch config restore --from backup.enc --passphrase-file backup.pass
xfetch config backups
xfetch config prune --keep 5
xfetch config prune --keep 5 --dry-run
xfetch --json --backup
xfetch --json --restore</code></pre>

<p>
  De forma predeterminada, los respaldos se guardan en el directorio de configuración de xfetch bajo
  <code>backups/</code> (normalmente <code>~/.config/xfetch/backups</code> en
  Linux). <code>--output</code> acepta un archivo o un directorio. Sin
  <code>--from</code>, <code>config restore</code> usa el respaldo más reciente según
  la marca de tiempo del propio paquete. <code>config backups</code> enumera los respaldos guardados;
  <code>config prune --keep N</code> elimina los respaldos normales más antiguos y deja
  intactos los respaldos de seguridad.
</p>

<p>
  La restauración siempre escribe un respaldo de seguridad llamado <code>pre-restore-*.json</code>
  antes de tocar los archivos. Los archivos se escriben de forma atómica y los directorios
  principales se crean. <code>--dry-run</code> imprime las rutas de destino
  sin escribir. Las entradas ausentes registradas al crear el respaldo se omiten. La
  configuración principal restaurada se valida y el resultado se informa en el
  campo <code>validation</code>. La restauración rechaza rutas fuera del
  directorio de configuración de xfetch, rutas que ascienden con <code>..</code> y enlaces simbólicos bajo
  la raíz de restauración; los tamaños de los paquetes y los recuentos de entradas están limitados.
</p>

<p>
  Con <code>--config &lt;PATH&gt;</code>, el archivo de configuración principal se restaura en
  esa ruta, mientras que los archivos auxiliares vuelven a sus ubicaciones originales.
  <code>--root &lt;DIR&gt;</code> reasigna cada archivo del directorio de configuración original
  a una nueva raíz, lo cual es útil para restaurar una configuración completa
  en otro lugar. <code>--allow-external-paths</code> permite explícitamente restaurar
  entradas fuera del directorio de configuración; no es seguro para respaldos que no son de confianza y
  no se puede combinar con <code>--root</code>.
</p>

<p>
  <code>--compress</code> escribe respaldos comprimidos con gzip. <code>--encrypt</code>
  escribe un respaldo cifrado con contraseña usando Argon2id y
  XChaCha20-Poly1305; la contraseña proviene de
  <code>--passphrase-file</code> o <code>XFETCH_BACKUP_PASSPHRASE</code>.
  La restauración detecta automáticamente contenedores JSON en texto plano, gzip y cifrados.
</p>

<p>
  Las sobrescrituras en tiempo de ejecución como <code>--theme</code>, <code>--layout</code> y
  <code>--modules</code> no se persisten en el respaldo; se capturan la configuración almacenada y
  sus archivos referenciados. Para config-roulette, el
  campo <code>resolved_config</code> es una instantánea de una invocación, mientras que las
  rutas sin procesar se preservan para una restauración fiel.
</p>

<p>
  Los respaldos son texto JSON (opcionalmente comprimido o cifrado) y pueden contener
  valores de configuración sensibles. En Unix, el archivo de respaldo se escribe con modo
  <code>0600</code>. Almacene los respaldos cifrados y los archivos de contraseña de forma segura.
</p>

<pre><code class="language-json">{
  "schema_version": 1,
  "created_unix": 1793987313,
  "created_unix_ms": 1793987313123,
  "created_utc": "2026-11-06T18:48:33Z",
  "xfetch_version": "1.0.7",
  "config_path": "/home/user/.config/xfetch/config.jsonc",
  "theme": "nord",
  "theme_path": "/home/user/.config/xfetch/themes/nord.jsonc",
  "config_providers": ["config-roulette"],
  "files": [
    {"role": "config", "path": "...", "content": "..."},
    {"role": "theme", "name": "nord", "path": "...", "content": "..."},
    {"role": "routes", "name": "config-roulette", "path": "...", "content": "..."},
    {"role": "route-config", "name": "a", "path": "...", "content": "..."},
    {"role": "logo", "path": "...", "encoding": "base64", "content": "..."},
    {"role": "addon-artifact", "name": "plugin:banner", "encoding": "base64", "content": "..."}
  ],
  "missing": [],
  "warnings": [],
  "resolved_config": {}
}</code></pre>

<h2>Comando de esquema</h2>

<pre><code class="language-bash">xfetch schema
xfetch schema fetch
xfetch schema backup
xfetch schema addon
xfetch schema update
xfetch schema doctor
xfetch schema config</code></pre>

<p>
  <code>schema</code> imprime documentos JSON Schema para las salidas
  legibles por máquina. <code>xfetch schema</code> imprime todos los esquemas en un solo objeto;
  <code>xfetch schema &lt;kind&gt;</code> imprime un esquema. Los esquemas son
  contratos descriptivos para las salidas <code>schema_version: 1</code>.
</p>

<h2>Desinstalación automática</h2>

<pre><code class="language-bash">xfetch self-uninstall
xfetch self-uninstall --purge
xfetch self-uninstall --purge --yes</code></pre>

<p>
  <code>self-uninstall</code> elimina el binario en ejecución y su respaldo de actualización.
  <code>--purge</code> también elimina el directorio de configuración de xfetch (incluidos
  temas, complementos y respaldos), la caché y los directorios de datos. Sin
  <code>--yes</code>, pide confirmación cuando stdin es una terminal y
  se niega a continuar en ejecuciones no interactivas.
</p>

<h2>Integración con el shell</h2>

<h3>Autocompletado</h3>

<pre><code class="language-bash">xfetch completions bash
xfetch completions zsh
xfetch completions fish
xfetch completions elvish
xfetch completions powershell</code></pre>

<p>Ejemplos:</p>

<pre><code class="language-bash"># Bash
xfetch completions bash > ~/.local/share/bash-completion/completions/xfetch

# Zsh
xfetch completions zsh > ~/.zfunc/_xfetch

# Fish
xfetch completions fish > ~/.config/fish/completions/xfetch.fish</code></pre>

<h3>Página de manual</h3>

<pre><code class="language-bash">xfetch man
xfetch man --output ~/.local/share/man/man1/xfetch.1</code></pre>

<h2>Códigos de salida</h2>

<table>
  <thead>
    <tr><th>Código</th><th>Significado</th></tr>
  </thead>
  <tbody>
    <tr><td><code>0</code></td><td>Éxito.</td></tr>
    <tr><td><code>1</code></td><td>Fallo genérico, fallos de doctor o <code>update --check</code> que encuentra una versión más reciente.</td></tr>
    <tr><td><code>2</code></td><td>Error de uso: opción no válida, combinación no válida o error de análisis de clap.</td></tr>
    <tr><td><code>3</code></td><td>Error de configuración.</td></tr>
    <tr><td><code>4</code></td><td>Error de red o solicitud bloqueada por <code>--offline</code>.</td></tr>
    <tr><td><code>5</code></td><td>Error de complemento.</td></tr>
    <tr><td><code>6</code></td><td>Error de actualización.</td></tr>
    <tr><td><code>7</code></td><td>No encontrado: módulo, clave de configuración o complemento desconocidos.</td></tr>
  </tbody>
</table>

<h2>Variables de entorno</h2>

<table>
  <thead>
    <tr><th>Variable</th><th>Efecto</th></tr>
  </thead>
  <tbody>
    <tr><td><code>XFETCH_PLUGIN_REPO</code></td><td>Repositorio de instalación de plugins predeterminado.</td></tr>
    <tr><td><code>XFETCH_EFFECT_REPO</code></td><td>Repositorio de instalación de efectos predeterminado.</td></tr>
    <tr><td><code>XFETCH_EXTENSION_REPO</code></td><td>Repositorio de instalación de extensiones predeterminado.</td></tr>
    <tr><td><code>XFETCH_PLUGIN_INDEX</code></td><td>URL o ruta local del catálogo de plugins.</td></tr>
    <tr><td><code>XFETCH_EFFECT_INDEX</code></td><td>URL o ruta local del catálogo de efectos.</td></tr>
    <tr><td><code>XFETCH_EXTENSION_INDEX</code></td><td>URL o ruta local del catálogo de extensiones.</td></tr>
    <tr><td><code>XFETCH_LOGOS_URL</code></td><td>URL base del catálogo de logos.</td></tr>
    <tr><td><code>XFETCH_THEME_INDEX</code></td><td>URL o ruta local del índice del registro de temas.</td></tr>
    <tr><td><code>XFETCH_COMMAND_INDEX</code></td><td>URL o ruta local del catálogo de complementos de comandos.</td></tr>
    <tr><td><code>XFETCH_COMMAND_REPO</code></td><td>Repositorio de instalación de complementos de comandos predeterminado.</td></tr>
    <tr><td><code>XFETCH_COMMAND_DEV_DIR</code></td><td>Directorio de desarrollo adicional para la búsqueda de comandos.</td></tr>
    <tr><td><code>XFETCH_LAYER_INDEX</code></td><td>URL o ruta local del catálogo central de enrutamiento de capas (predeterminado: <code>xfetch-layers/catalog</code>).</td></tr>
    <tr><td><code>XFETCH_LAYER_REPO</code></td><td>Repositorio de capas de respaldo cuando el enrutamiento no encuentra coincidencia (predeterminado: <code>xfetch-layers/dev</code>).</td></tr>
    <tr><td><code>XFETCH_LAYER_DEV_DIR</code></td><td>Directorio de desarrollo adicional para la búsqueda de capas.</td></tr>
    <tr><td><code>XFETCH_ALLOW_BUILD</code></td><td>Permite ejecutar comandos de compilación del manifiesto de forma no interactiva (<code>1</code>, <code>true</code> o <code>yes</code>).</td></tr>
    <tr><td><code>XFETCH_REQUIRE_SIGNATURE</code></td><td>Hace que <code>xfetch update</code> falle cuando faltan cosign o el paquete de firmas.</td></tr>
    <tr><td><code>XFETCH_BACKUP_PASSPHRASE</code></td><td>Contraseña para los respaldos de configuración cifrados.</td></tr>
    <tr><td><code>VISUAL</code>, <code>EDITOR</code></td><td>Editor usado por <code>xfetch config edit</code>.</td></tr>
    <tr><td><code>XFETCH_PLUGIN_DEV_DIR</code></td><td>Directorio de desarrollo adicional para la búsqueda de plugins.</td></tr>
    <tr><td><code>XPM_AUR_STATE</code></td><td>Sustituye el archivo de estado de xpm-aur usado para los recuentos de paquetes.</td></tr>
    <tr><td><code>XDG_CONFIG_HOME</code></td><td>Raíz de configuración (predeterminado: <code>~/.config</code>).</td></tr>
    <tr><td><code>XDG_CACHE_HOME</code></td><td>Raíz de caché (predeterminado: <code>~/.cache</code>).</td></tr>
    <tr><td><code>XDG_STATE_HOME</code></td><td>Raíz de estado (predeterminado: <code>~/.local/state</code>).</td></tr>
    <tr><td><code>KITTY_WINDOW_ID</code></td><td>Habilita el protocolo gráfico de Kitty cuando está definida.</td></tr>
    <tr><td><code>TERM_PROGRAM</code>, <code>LC_TERMINAL</code></td><td>Selecciona imágenes en línea compatibles con iTerm cuando se admiten.</td></tr>
  </tbody>
</table>

<h2>Notas por plataforma</h2>

<table>
  <thead>
    <tr><th>Plataforma</th><th>Notas</th></tr>
  </thead>
  <tbody>
    <tr><td>Linux</td><td>Configuración en <code>~/.config/xfetch</code>. Los recuentos de paquetes leen bases de datos locales. El modo demonio usa una región de desplazamiento de la terminal.</td></tr>
    <tr><td>macOS</td><td>Configuración en <code>~/Library/Application Support/xfetch</code> con un enlace simbólico desde la ruta XDG. Las instalaciones de Homebrew se actualizan mediante Homebrew.</td></tr>
    <tr><td>Windows</td><td>Configuración en <code>%APPDATA%\xfetch</code>. Instale con <code>winget install xfetch</code> o los instaladores de PowerShell. El actualizador usa <code>self-replace</code>; las actualizaciones gestionadas por winget se delegan a <code>winget upgrade</code>. El modo demonio usa un proceso trabajador en lugar de <code>fork</code>.</td></tr>
  </tbody>
</table>

<p>
  Las imágenes usan el protocolo gráfico de Kitty cuando está disponible, imágenes en línea de iTerm en
  terminales compatibles y medios bloques en caso contrario. Los colores del texto se controlan con
  <code>--color</code>; las imágenes no se ven afectadas por <code>--no-color</code>.
</p>

<h2>Ejemplos</h2>

<pre><code class="language-bash"># Fetch normal
xfetch

# Salida legible por máquina
xfetch --json
xfetch --json --benchmark

# Valores específicos
xfetch --get os,cpu,memory
xfetch --get version

# Sobrescrituras en tiempo de ejecución
xfetch --layout right --theme dracula
xfetch --modules os,kernel,cpu,memory --no-color
xfetch --format '{{os}} | {{kernel}} | {{uptime}}'
xfetch --format '{{#if gpu}}gpu: {{gpu|join:", "}}{{else}}no gpu{{/if}}'

# Diagnósticos
xfetch doctor
xfetch doctor --network --json
xfetch doctor --fix

# Configuración
xfetch config validate
xfetch config print
xfetch config get layout
xfetch config set layout right
xfetch config set modules.1 kernel
xfetch config unset colors.cpu
xfetch config reset --yes
xfetch config edit
xfetch config backups
xfetch config prune --keep 5
xfetch --backup
xfetch --restore
xfetch config backup --output ~/backups --compress
xfetch config backup --output ~/backups/secure.enc --encrypt --passphrase-file pass.txt
xfetch config restore --from ~/backups --dry-run
xfetch config restore --root ~/restored

# Temas y logos
xfetch theme search dark
xfetch theme install nord
xfetch theme update --all --check
xfetch logo list
xfetch logo preview arch

# Complementos de comandos
xfetch command install github
xfetch run github -- rust-lang/rust
xfetch --json run github -- rust-lang/rust
xfetch --layout right run github --render -- rust-lang/rust

# Complementos
xfetch addon plugin install banner
xfetch plugin update --all --check
xfetch addon plugin list --json
xfetch effects install decrypt
xfetch extension install config-roulette

# Integración con el shell
xfetch completions zsh
xfetch man --output ~/.local/share/man/man1/xfetch.1
xfetch schema fetch

# Actualizaciones
xfetch update --check
xfetch update --check --json
xfetch update
xfetch update --rollback

# Eliminar xfetch
xfetch self-uninstall --purge --yes</code></pre>

<h2>Notas de seguridad</h2>

<ul>
  <li>Los complementos nativos se ejecutan sin sandbox con los privilegios del usuario actual.</li>
  <li>Los complementos Wasm usan la política de manifiesto de denegación por defecto, con límites de tiempo, memoria, salida, llamadas al host y capacidades.</li>
  <li><code>--sha256</code> al instalar es la fijación de procedencia; sustituye al resumen del manifiesto.</li>
  <li>Las descargas de catálogos tienen límites y se comprueban contra el esquema.</li>
  <li>Los respaldos de configuración contienen la configuración sin procesar, los archivos de tema/ruta referenciados y, con <code>--with-addons</code>, artefactos de complementos. Almacénelos en consecuencia. En Unix se escriben con modo <code>0600</code>.</li>
  <li>Los respaldos cifrados usan Argon2id y XChaCha20-Poly1305. Pase la contraseña mediante <code>--passphrase-file</code> o <code>XFETCH_BACKUP_PASSPHRASE</code>; no la escriba directamente en la línea de comandos.</li>
  <li><code>--offline</code> bloquea las llamadas de red de xfetch, pero los complementos nativos son código de confianza y aún pueden hacer sus propias solicitudes de red. Los complementos Wasm siguen regidos por la política del manifiesto.</li>
  <li>Nunca coloque secretos en archivos de configuración, manifiestos de complementos ni líneas de comandos; prefiera variables de entorno proporcionadas por su shell o su gestor de secretos.</li>
</ul>

<h2>Registro</h2>

<pre><code class="language-bash">xfetch --log-level debug
xfetch --log-level trace --verbose
xfetch --log-json --log-level debug
xfetch --log-level warn --quiet
xfetch --log-level off</code></pre>

<p>
  Los niveles de registro son <code>off</code>, <code>error</code>, <code>warn</code>,
  <code>info</code>, <code>debug</code> y <code>trace</code>. Los errores fatales de la CLI
  siempre se imprimen. <code>--quiet</code> se asigna a <code>warn</code>;
  <code>--verbose</code> se asigna a <code>debug</code>; un
  <code>--log-level</code> explícito prevalece. <code>--log-json</code> escribe
  líneas <code>{"level": "...", "target": "xfetch", "message": "..."}</code> en
  stderr, manteniendo stdout limpio para los resultados de comandos y <code>--json</code>.
</p>

<h2>Comandos de diagnóstico</h2>

<pre><code class="language-bash">xfetch paths
xfetch paths --json
xfetch env
xfetch env --json
xfetch build-info
xfetch build-info --json</code></pre>

<p>
  <code>paths</code> imprime las rutas resueltas del archivo de configuración, del directorio de configuración, de temas,
  plugins, efectos, extensiones, respaldos, caché y datos.
  <code>env</code> añade información de compilación, detalles de la plataforma, variables de
  entorno (terminal, sesión, XDG), ajustes de tiempo de ejecución y el mismo mapa de rutas.
  <code>build-info</code> imprime la versión, el sistema operativo/arquitectura de destino, el perfil de
  compilación y las funcionalidades habilitadas (actualización, cifrado). Los tres admiten
  <code>--json</code>.
</p>

<h2 id="share-mode">Modo para compartir</h2>

<pre><code class="language-bash">xfetch --share
xfetch --share --json
xfetch --share --config ~/.config/xfetch/config.jsonc</code></pre>

<p>
  <code>xfetch --share</code> imprime los módulos configurados como líneas simples
  <code>key: value</code> sin logo, iconos de módulo ni colores.
  <code>xfetch --share --json</code> imprime los mismos campos como
  <code>{"schema_version": 1, "values": {...}}</code>.
</p>

<p>
  El modo para compartir omite los títulos de grupo personalizados e incluye los módulos dentro de cada grupo
  que superan los filtros para compartir.
</p>

<p>
  El modo para compartir siempre oculta los módulos principales identificativos: <code>user</code>,
  <code>hostname</code>/<code>host</code>, <code>header</code>,
  <code>local_ip</code>, <code>local_ip:v6</code>, <code>public_ip</code>,
  <code>interfaces</code> (incluido <code>interfaces:link</code>),
  <code>neighbors</code>, <code>dns</code>, <code>wifi</code> y la salida de plugins.
  También descarta la
  fila <code>palette</code> porque está formada por glifos de color. No ejecuta
  plugins de información, proveedores de configuración, efectos ni animaciones de logo, y desactiva
  la obtención de la IP pública. Añada claves de módulo a <code>share_hide</code> en la configuración
  para ocultar más módulos; estos valores predeterminados siempre se aplican. Ocultar
  <code>packages</code> también oculta <code>packages:&lt;manager&gt;</code>, y
  ocultar <code>plugin</code> oculta todas las claves de plugin.
</p>

<pre><code class="language-jsonc">{
    "share_hide": ["disk", "battery"]
}</code></pre>

<p>
  El modo para compartir solo acepta <code>--json</code> y un <code>--config &lt;PATH&gt;</code>
  opcional junto con <code>--share</code>. Revise las
  versiones del sistema informadas antes de publicarlas.
</p>

<h2>Prueba en sandbox</h2>

<p>
  Compile el binario de versión final y ejecute el sandbox de extremo a extremo:
</p>

<pre><code class="language-bash">cargo build --release --locked
bash scripts/test-cli-sandbox.sh</code></pre>

<p>
  El script usa un <code>HOME</code> aislado y directorios XDG, ejercita
  los modos de salida, las sobrescrituras, las plantillas, la edición de configuración, doctor (incluido
  <code>--fix</code>), temas y logos, complementos, capas opcionales de tiempo de ejecución, autocompletado, página de
  manual, esquema, respaldo/restauración (compresión, cifrado, recursos, complementos y
  reasignación de raíz), reversión de actualización, desinstalación automática y una configuración de config-roulette
  con una extensión falsa. Imprime la ruta del sandbox y un resumen de aprobados/fallidos.
</p>

<h2>Documentos relacionados</h2>

<ul>
  <li><a href="INSTALLATION.md">Instalación</a></li>
  <li><a href="CONFIGURATION.md">Configuración</a></li>
  <li><a href="LAYOUTS.md">Diseños</a></li>
  <li><a href="DAEMON.md">Modo demonio</a></li>
  <li><a href="GEN_CONFIG.md">Generación de configuración</a></li>
  <li><a href="PLUGINS.md">Plugins</a></li>
  <li><a href="EFFECTS.md">Efectos</a></li>
  <li><a href="EXTENSIONS.md">Extensiones</a></li>
  <li><a href="THEMES.md">Temas</a></li>
  <li><a href="WASM.md">Guests de WebAssembly</a></li>
  <li><a href="UNINSTALLATION.md">Desinstalación</a></li>
</ul>
