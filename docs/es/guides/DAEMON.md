<h1>Modo daemon</h1>

<p>
  El modo daemon fija un fetch animado en la parte superior de la terminal y lo
  repite en bucle en segundo plano, así que el prompt del shell sigue siendo utilizable
  debajo — sin divisiones ni un multiplexor de terminal adicional.
</p>

<h2>Cómo funciona</h2>

<p>
  Cuando el modo daemon está activo, xfetch se bifurca en segundo plano (fork): el
  proceso padre escribe su PID en <code>~/.config/xfetch/daemon.pid</code> y sale de
  inmediato, así que el prompt del shell vuelve al instante. El proceso hijo sigue
  renderizando el bucle de animación fijado en la parte superior de la terminal,
  reservando las filas superiores con una región de desplazamiento (scroll region) de
  terminal (<code>DECSTBM</code>) y dibujando cada fotograma con posicionamiento
  absoluto del cursor.
</p>

<p>No se requiere configuración adicional del shell — todo se activa desde el JSON.</p>

<p>
  En Windows no existe <code>fork</code>: el padre renderiza el primer fotograma y
  lanza una copia de sí mismo como worker (proceso trabajador) que hereda la consola,
  y <code>xfetch --daemon-stop</code> señaliza un evento de detención con nombre
  (recurriendo a terminar el worker como alternativa) para que la terminal se
  restaure en cualquiera de los dos casos. El worker también sale por sí solo cuando
  el shell abandona la consola — el equivalente en Windows del cierre de pty (pty
  hangup). La región de desplazamiento, las filas absolutas y el guardado/restauración
  del cursor son iguales en todas las plataformas.
</p>

<h2>Activación</h2>

<p>Desde la CLI:</p>

<pre><code class="language-bash">xfetch --daemon</code></pre>

<p>O desde el archivo de configuración:</p>

<pre><code class="language-jsonc">{
    "daemon": true,
    "logo_animation": {
        "plugin": "animate-logo",
        "style": "frame",
        "fps": 6,
        "frames_path": "~/.config/xfetch/logos/fox.txt"
    }
}</code></pre>

<p>
  La opción de CLI <code>--daemon</code> anula el valor de configuración
  <code>daemon</code>. La referencia completa de opciones, incluidas
  <code>--no-daemon-live</code>, <code>--daemon-live-stop</code> y
  <code>--daemon-live-reload</code>, está en <a href="CLI.md">CLI.md</a>.
</p>

<h2>Detener el daemon</h2>

<pre><code class="language-bash">xfetch --daemon-stop</code></pre>

<p>
  Esto lee el PID de <code>~/.config/xfetch/daemon.pid</code>, verifica que sea un
  proceso de xfetch, envía <code>SIGTERM</code> y restaura la terminal (cursor
  visible, región de desplazamiento restablecida, archivo PID eliminado).
</p>

<p>
  En Windows el mismo comando señaliza el evento de detención con nombre del worker
  en lugar de <code>SIGTERM</code>; si el worker no sale en un segundo, se termina y
  la terminal se restaura desde el comando de detención. El PID se valida contra el
  nombre de la imagen de proceso (<code>xfetch.exe</code>), replicando la
  comprobación de <code>/proc/&lt;pid&gt;/comm</code> en Linux.
</p>

<h2>Configuración</h2>

<table>
  <thead>
    <tr><th>Campo</th><th>Tipo</th><th>Predeterminado</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>daemon</code></td><td>boolean</td><td><code>false</code></td>
      <td>Activa el modo daemon.</td>
    </tr>
    <tr>
      <td><code>daemon_min_rows</code></td><td>number</td><td>6</td>
      <td>Número mínimo de filas de terminal que se dejan libres debajo del bloque fijado para la salida de comandos.</td>
    </tr>
  </tbody>
</table>

<h2>Detalles del comportamiento</h2>

<ul>
  <li>La animación solo se ejecuta en terminales TTY (interactivas); en redirecciones o tuberías se muestra el logo estático.</li>
  <li>Requiere un bloque <code>logo_animation</code> con un plugin (p. ej., <code>animate-logo</code>); sin él, el modo daemon no hace nada.</li>
  <li>El bloque fijado se redibuja en una sola escritura atómica por fotograma, el cursor se restaura después de cada fotograma (la entrada tecleada nunca se ve afectada) y la región de desplazamiento se reafirma en cada fotograma.</li>
  <li>Los cambios de tamaño de la terminal (<code>SIGWINCH</code>) se detectan y la geometría se recalcula automáticamente.</li>
  <li>En modo daemon la animación se repite indefinidamente: se ignoran <code>duration_ms</code> y <code>loop</code> en <code>logo_animation</code>. Para una animación finita que se detenga por sí sola, use <code>"daemon": false</code>.</li>
</ul>

<h2>Altura de la terminal</h2>

<p>
  Las figuras altas (p. ej., <code>cat</code> ~29 filas, <code>matrix</code> ~24
  filas) ocupan casi toda una terminal de 30 filas y dejan poco espacio para la
  salida de comandos. El daemon reserva las filas superiores para el logo y mantiene
  la salida de comandos en la altura restante debajo de él. Para terminales estándar
  se recomiendan figuras de altura media (~13-17 filas).
</p>

<h2>Notas y solución de problemas</h2>

<ul>
  <li><code>~/.config/xfetch/daemon.rows</code> almacena la altura del bloque fijado, disponible para una integración opcional con el shell.</li>
  <li>Si la terminal se cierra mientras el daemon se ejecuta, el daemon sale por sí solo: ambos daemons sondean su stdout en busca del cierre de pty (pty hangup) y se apagan limpiamente (terminal restaurada, archivos PID eliminados) en lugar de quedar como huérfanos.</li>
  <li>Si el archivo PID falta o está obsoleto, <code>xfetch --daemon-stop</code> informa «No daemon running» (no hay ningún daemon en ejecución) y limpia el archivo obsoleto.</li>
  <li>Un daemon terminado con <code>SIGKILL</code> no puede limpiar tras de sí; <code>xfetch --daemon-stop</code> (o <code>pkill xfetch</code>) elimina el archivo residual.</li>
</ul>

<h2>Daemon de estadísticas en vivo</h2>

<p>
  El <strong>daemon de estadísticas en vivo</strong> (<code>daemon_live</code>) es un
  hermano del daemon de logo animado: fija el bloque del fetch en la parte superior
  de la terminal y <strong>vuelve a sondear un subconjunto ligero de módulos cada
  pocos segundos</strong>, volviendo a renderizar el bloque con valores frescos
  (cpu, memory, swap, disk, battery, uptime, datetime). Su fetch deja de ser una
  instantánea estática y se convierte en un panel en vivo — piense en «conky fijado
  en la parte superior», no en un btop interactivo.
</p>

<p>
  El daemon animado existente no se toca: los dos modos son independientes y
  comparten la misma maquinaria de fijación y región de desplazamiento.
</p>

<h3>Activación</h3>

<pre><code class="language-jsonc">{
    "daemon_live": true,
    "daemon_live_refresh": 2
}</code></pre>

<p>La activación es solo por configuración; las opciones de terminal solo desactivan, detienen o fuerzan:</p>

<pre><code class="language-bash">xfetch --no-daemon-live       # desactiva aunque la configuración lo habilite
xfetch --daemon-live-stop     # detiene el daemon en vivo en ejecución
xfetch --daemon-live-reload   # fuerza la recarga en caliente (igual que "daemon_live_reload": true)</code></pre>

<h3>Configuración</h3>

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
      <td>Segundos entre actualizaciones. De forma predeterminada, la política de la plataforma (<code>platform/&lt;os&gt;/live.rs</code>): Linux 2, macOS 3, Windows 5.</td>
    </tr>
    <tr>
      <td><code>daemon_live_modules</code></td><td>array</td><td>según la plataforma</td>
      <td>Módulos mostrados (y actualizados). De forma predeterminada, el conjunto en vivo de la plataforma: Linux/macOS <code>cpu, memory, swap, disk, battery, uptime, datetime</code>; Windows excluye <code>battery</code> (opcional: debe volver a añadirlo si lo desea).</td>
    </tr>
    <tr>
      <td><code>daemon_live_reload</code></td><td>boolean</td><td><code>false</code></td>
      <td>Recarga en caliente: vigila el archivo de configuración (y el tema activo) y vuelve a aplicar los cambios — módulos, colores, iconos, diseño, logo, cadencia de actualización — sin reiniciar el daemon. Opción de CLI equivalente: <code>--daemon-live-reload</code>.</td>
    </tr>
  </tbody>
</table>

<h3>Detalles del comportamiento</h3>

<ul>
  <li>Si <code>logo_animation</code> está configurado, el logo sigue animándose mientras el contenido se actualiza en vivo; en caso contrario, el logo es estático.</li>
  <li>Solo se sondean los módulos de <code>daemon_live_modules</code> en cada ciclo — el trabajo pesado (paquetes, IP pública, plugins) nunca se vuelve a ejecutar.</li>
  <li>El archivo PID es <code>~/.config/xfetch/daemon_live.pid</code>, separado del daemon animado; <code>--daemon-live-stop</code> apunta a él.</li>
  <li>Los cambios de tamaño se gestionan como en el daemon animado; <code>daemon_min_rows</code> se aplica a ambos.</li>
  <li>La recarga en caliente comprueba las fechas de modificación (mtimes) de los archivos (configuración + tema) mediante un sondeo ligero; los cambios se recogen en ~100 ms. Volver a aplicar también vuelve a ejecutar los proveedores de configuración (extensiones) y, cuando cambian los ajustes de animación, relanza el plugin del logo. Para detener el daemon siga usando <code>--daemon-live-stop</code> — poner <code>daemon_live</code> de nuevo en <code>false</code> no detiene un daemon en ejecución.</li>
</ul>
