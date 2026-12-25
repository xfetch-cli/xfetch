<h1>Configuración de submódulos</h1>

<p>
  Cada valor que renderiza xfetch es un <em>submódulo</em>: una clave de módulo (p. ej., <code>cpu</code>) que produce un valor, un icono y una clave de fila opcional. Dos mapas de configuración le dan control total sobre el aspecto de los submódulos, sin tocar la lógica de sondeo:
</p>

<ul>
  <li><code>labels</code> — renombra u oculta la clave de fila que se muestra para cada módulo.</li>
  <li><code>formats</code> — reemplaza el valor de un módulo por una plantilla con marcadores de posición <code>{field}</code>.</li>
</ul>

<p>
  Ambos son opcionales y aditivos: un mapa vacío (o una clave ausente) conserva la salida predeterminada byte a byte, de modo que las configuraciones existentes siguen funcionando sin cambios. El formateo se aplica una sola vez, cuando se construye el árbol de renderizado, por lo que funciona de forma idéntica en <strong>todos los layouts</strong> (classic y variantes, compact, minimal, section, section-box, tree, custom-x) y en ambos daemons (animated-logo y live stats).
</p>

<h2><code>labels</code> — Claves de fila</h2>

<p>
  El mapa <code>labels</code> renombra la clave que se muestra para un módulo. Una cadena vacía oculta la clave por completo y deja una fila con solo el icono. Los módulos sin entrada conservan su nombre de módulo.
</p>

<table>
  <thead>
    <tr><th>Campo</th><th>Tipo</th><th>Valor predeterminado</th><th>Descripción</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>labels</code></td><td>objeto</td><td><code>{}</code></td>
      <td>Etiquetas de clave por módulo: <code>&quot;cpu&quot;: &quot;procesador&quot;</code> renombra la clave; <code>&quot;gpu&quot;: &quot;&quot;</code> la oculta. Los colores siguen usando la clave de módulo sin procesar, por lo que renombrar nunca rompe la asignación de colores.</td>
    </tr>
  </tbody>
</table>

<pre><code class="language-jsonc">{
    &quot;labels&quot;: {
        &quot;cpu&quot;: &quot;procesador&quot;,
        &quot;gpu&quot;: &quot;&quot;,
        &quot;memory&quot;: &quot;ram&quot;
    }
}</code></pre>

<h2><code>formats</code> — Plantillas de valor</h2>

<p>
  El mapa <code>formats</code> reemplaza el valor de un módulo por una cadena de plantilla. Los marcadores de posición <code>{field}</code> se sustituyen por los campos del módulo. Reglas:
</p>

<ul>
  <li>Los marcadores de posición desconocidos se renderizan vacíos.</li>
  <li><code>{{</code> y <code>}}</code> escapan llaves literales.</li>
  <li>Los módulos sin entrada usan la plantilla predeterminada <code>{value}</code> (la salida actual).</li>
</ul>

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
      <td>
        <code>{brand}</code> marca sin procesar<br>
        <code>{model}</code> marca limpia (se eliminan <code>(R)</code>/<code>(TM)</code>, <code>CPU @ ...</code> y los sufijos de recuento de núcleos)<br>
        <code>{cores}</code> número de núcleos lógicos<br>
        <code>{freq}</code> frecuencia (<code>3.00 GHz</code>)
      </td>
      <td><code>&quot;cpu&quot;: &quot;{model} · {cores} núcleos · {freq}&quot;</code></td>
    </tr>
    <tr>
      <td><code>gpu</code></td>
      <td>
        <code>{name}</code> nombre del dispositivo<br>
        <code>{vendor}</code> fabricante (<code>NVIDIA</code>, <code>AMD</code>, <code>Intel</code>, <code>Apple</code>, ...)<br>
        <code>{model}</code> modelo de mejor esfuerzo (sin fabricante, prefijo de línea de producto ni VRAM)<br>
        <code>{vram}</code> VRAM final (<code>6GB</code>), cuando está presente
      </td>
      <td><code>&quot;gpu&quot;: &quot;{vendor} {model}&quot;</code></td>
    </tr>
    <tr>
      <td><code>memory</code>, <code>swap</code></td>
      <td><code>{used}</code>, <code>{total}</code> (con unidad), <code>{percent}</code> (solo el número)</td>
      <td><code>&quot;memory&quot;: &quot;{used} / {total} ({percent}%)&quot;</code></td>
    </tr>
    <tr>
      <td><code>disk</code></td>
      <td>campos de memoria más <code>{fs}</code> (nombre del sistema de archivos, cuando se muestra)</td>
      <td><code>&quot;disk&quot;: &quot;{used} en {fs}&quot;</code></td>
    </tr>
    <tr>
      <td><code>os</code></td>
      <td><code>{distro}</code>, <code>{version}</code>, <code>{arch}</code>, <code>{wsl}</code> (solo con la decoración de WSL)</td>
      <td><code>&quot;os&quot;: &quot;{distro} {version} ({arch})&quot;</code></td>
    </tr>
    <tr>
      <td><code>packages</code></td>
      <td>un campo por gestor de paquetes (<code>{pacman}</code>, <code>{aur}</code>, <code>{dpkg}</code>, ...), más <code>{count}</code>/<code>{manager}</code> (primera entrada) y <code>{managers}</code> (nombres unidos)</td>
      <td><code>&quot;packages&quot;: &quot;pkg: {pacman} · aur: {aur}&quot;</code></td>
    </tr>
    <tr>
      <td><code>battery</code></td>
      <td><code>{percent}</code> (solo el número), <code>{state}</code> (<code>Charging</code>, <code>Discharging</code>, ...)</td>
      <td><code>&quot;battery&quot;: &quot;{percent}% [{state}]&quot;</code></td>
    </tr>
    <tr>
      <td><code>uptime</code></td>
      <td><code>{days}</code>, <code>{hours}</code>, <code>{mins}</code> (los días se derivan del total de horas)</td>
      <td><code>&quot;uptime&quot;: &quot;{days}d {hours}h {mins}m&quot;</code></td>
    </tr>
    <tr>
      <td><code>datetime</code></td>
      <td><code>{date}</code>, <code>{time}</code></td>
      <td><code>&quot;datetime&quot;: &quot;{date} | {time}&quot;</code></td>
    </tr>
  </tbody>
</table>

<pre><code class="language-jsonc">{
    &quot;formats&quot;: {
        &quot;cpu&quot;: &quot;{model} ({cores}) @ {freq}&quot;,
        &quot;gpu&quot;: &quot;{vendor} {model}&quot;,
        &quot;memory&quot;: &quot;{value}&quot;
    }
}</code></pre>

<h2>Ejemplos</h2>

<p>
  Valores originales y el resultado que producen las plantillas:
</p>

<table>
  <thead>
    <tr><th>Módulo</th><th>Valor original</th><th>Plantilla</th><th>Resultado</th></tr>
  </thead>
  <tbody>
    <tr>
      <td><code>cpu</code></td>
      <td><code>Intel(R) Core(TM) i5-7400 CPU @ 3.00GHz (4) @ 3.00 GHz</code></td>
      <td><code>{model}</code></td>
      <td><code>Intel Core i5-7400</code></td>
    </tr>
    <tr>
      <td><code>cpu</code></td>
      <td><code>AMD Ryzen 7 5800X 8-Core Processor (8) @ 4.70 GHz</code></td>
      <td><code>{model} ({cores}) @ {freq}</code></td>
      <td><code>AMD Ryzen 7 5800X (8) @ 4.70 GHz</code></td>
    </tr>
    <tr>
      <td><code>gpu</code></td>
      <td><code>NVIDIA GeForce GTX 1060 6GB</code></td>
      <td><code>{vendor} {model}</code></td>
      <td><code>NVIDIA GTX 1060</code></td>
    </tr>
    <tr>
      <td><code>gpu</code></td>
      <td><code>GP106 [GeForce GTX 1060 6GB]</code> (lspci)</td>
      <td><code>{model}</code></td>
      <td><code>GTX 1060</code></td>
    </tr>
  </tbody>
</table>

<h2>Campos de GPU por plataforma</h2>

<p>
  La extracción de campos de GPU reside donde reside la salida de la sonda: cada plataforma conoce la forma de su propia salida:
</p>

<table>
  <thead>
    <tr><th>Plataforma</th><th>Sonda</th><th>Ejemplo original</th><th>Extracción</th></tr>
  </thead>
  <tbody>
    <tr>
      <td>Linux</td>
      <td><code>lspci -mm</code></td>
      <td><code>GP106 [GeForce GTX 1060 6GB]</code></td>
      <td><code>{name}</code> de la descripción entre corchetes, y luego las reglas compartidas de fabricante/VRAM/modelo.</td>
    </tr>
    <tr>
      <td>Windows</td>
      <td><code>wmic</code> / PowerShell CIM</td>
      <td><code>NVIDIA GeForce GTX 1060 6GB</code></td>
      <td>Nombre del dispositivo sin más; se separan la palabra del fabricante y la VRAM.</td>
    </tr>
    <tr>
      <td>macOS</td>
      <td><code>system_profiler</code> (Chipset Model)</td>
      <td><code>Apple M2 Pro</code></td>
      <td>Nombre del dispositivo sin más; se separan la palabra del fabricante y la VRAM.</td>
    </tr>
  </tbody>
</table>

<p>
  Las reglas compartidas (detección de fabricante, VRAM final, limpieza del modelo) viven en <code>platform/shared/gpu.rs</code> y están cubiertas por pruebas unitarias.
</p>

<h2>Escapes y campos vacíos</h2>

<pre><code class="language-jsonc">{
    &quot;formats&quot;: {
        // {{ and }} produce literal braces:
        &quot;os&quot;: &quot;{{ {value} }}&quot;,          // &quot;{ Ubuntu 24.04 }&quot;
        // unknown fields render empty:
        &quot;hostname&quot;: &quot;[{unknown}] {value}&quot; // &quot;[ ] myhost&quot;
    }
}</code></pre>

<h2>Relacionados</h2>

<ul>
  <li><a href="CONFIGURATION.md">CONFIGURATION.md</a> — el resto de la superficie de configuración (módulos, iconos, colores, layout).</li>
  <li><a href="LAYOUTS.md">LAYOUTS.md</a> — los layouts a los que se aplican estas etiquetas y formatos.</li>
</ul>
