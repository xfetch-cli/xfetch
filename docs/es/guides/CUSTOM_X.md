<h1>Layout Custom-X</h1>

<p>
  <code>custom-x</code> es el layout más flexible de <code>xfetch</code>: cada línea
  de borde es una <strong>plantilla literal</strong> que usted escribe en el
  objeto de configuración <code>custom_x</code>. Usted decide los caracteres, el tamaño, los
  separadores internos e incluso puede añadir líneas extra — nada está codificado de forma fija.
</p>

<h2>Activación</h2>

<pre><code class="language-jsonc">{
    "layout": "custom-x",
    "custom_x": {
        // ... your templates ...
    }
}</code></pre>

<h2>Plantillas y marcadores de posición</h2>

<p>Todas las líneas de borde son cadenas (plantillas) que admiten dos marcadores de posición:</p>

<ul>
  <li>
    <code>{fill}</code> — repite el carácter <code>fill</code> hasta que la línea
    alcanza el ancho de la caja. Las plantillas <em>sin</em> <code>{fill}</code> se
    extienden con el carácter <code>fill</code> al final; las plantillas
    <em>más largas</em> que el contenido definen el ancho de la caja.
  </li>
  <li>
    <code>{title}</code> — se reemplaza por el título del grupo actual (en las
    plantillas <code>group_title</code> y <code>top</code>).
  </li>
</ul>

<h2>Opciones</h2>

<table>
  <thead>
    <tr>
      <th>Opción</th>
      <th>Valor predeterminado</th>
      <th>Descripción</th>
    </tr>
  </thead>
  <tbody>
    <tr>
      <td><code>top</code></td>
      <td><code>╭─ {title}{fill}╮</code></td>
      <td>Plantilla del borde superior. Una cadena vacía lo desactiva.</td>
    </tr>
    <tr>
      <td><code>bottom</code></td>
      <td><code>╰{fill}╯</code></td>
      <td>Plantilla del borde inferior. Una cadena vacía lo desactiva.</td>
    </tr>
    <tr>
      <td><code>left</code></td>
      <td><code>│</code></td>
      <td>Prefijo de cada fila de contenido (puede tener varios caracteres).</td>
    </tr>
    <tr>
      <td><code>right</code></td>
      <td><code>│</code></td>
      <td>Sufijo de cada fila de contenido.</td>
    </tr>
    <tr>
      <td><code>fill</code></td>
      <td><code>─</code></td>
      <td>Carácter que usa <code>{fill}</code> y que sirve para extender las plantillas cortas.</td>
    </tr>
    <tr>
      <td><code>padding</code></td>
      <td><code>1</code></td>
      <td>Espacios entre los bordes laterales y el contenido.</td>
    </tr>
    <tr>
      <td><code>width</code></td>
      <td><code>"auto"</code></td>
      <td>
        <code>"auto"</code> ajusta la caja al contenido; <code>"full"</code>
        la estira hasta el final de la línea de la terminal (teniendo en cuenta la columna
        del logo y restando <code>full_margin</code>); un número establece un ancho fijo en
        columnas.
      </td>
    </tr>
    <tr>
      <td><code>full_margin</code></td>
      <td><code>2</code></td>
      <td>Celdas que se dejan libres en el borde derecho con <code>width: "full"</code> (evita la columna de salto de línea de la terminal).</td>
    </tr>
    <tr>
      <td><code>group_title</code></td>
      <td><code>── {title} ──</code></td>
      <td>Plantilla que se renderiza cuando empieza un grupo de módulos. Una cadena vacía oculta los títulos de grupo.</td>
    </tr>
    <tr>
      <td><code>divider</code></td>
      <td><code></code> (desactivado)</td>
      <td>Plantilla que se renderiza como separador interno. Una cadena vacía lo desactiva.</td>
    </tr>
    <tr>
      <td><code>divider_between</code></td>
      <td><code>"groups"</code></td>
      <td>
        Dónde aparecen los divisores: <code>"groups"</code> (entre grupos),
        <code>"modules"</code> (también entre cada módulo dentro de los grupos) o
        <code>"none"</code>.
      </td>
    </tr>
    <tr>
      <td><code>module_top</code></td>
      <td><code></code> (desactivado)</td>
      <td>Plantilla que se renderiza sobre cada fila de módulo: envuelve cada módulo en su propia caja.</td>
    </tr>
    <tr>
      <td><code>module_bottom</code></td>
      <td><code></code> (desactivado)</td>
      <td>Plantilla que se renderiza debajo de cada fila de módulo.</td>
    </tr>
    <tr>
      <td><code>header_lines</code></td>
      <td><code>[]</code></td>
      <td>Líneas literales adicionales que se renderizan después del borde superior (se permiten plantillas con marcadores de posición).</td>
    </tr>
    <tr>
      <td><code>footer_lines</code></td>
      <td><code>[]</code></td>
      <td>Líneas literales adicionales que se renderizan antes del borde inferior.</td>
    </tr>
  </tbody>
</table>

<h2>Ejemplo</h2>

<p>
  Todo dentro de un gran marco, cada título de grupo enmarcado y cada módulo
  envuelto en su propia caja:
</p>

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
        "full_margin": 2,
        "group_title": "╭─── {title} ───{fill}╮",
        "module_top": "╠{fill}╣",
        "module_bottom": "╠{fill}╣",
        "divider_between": "none"
    },
    "modules": [
        { "type": "group", "title": "Hardware", "modules": ["cpu", "gpu"] },
        { "type": "group", "title": "Software", "modules": ["os", "kernel"] }
    ]
}</code></pre>

<p><strong>Resultado:</strong></p>

<pre><code>╔═══════ XFETCH ═════════════════════════╗
╭─── Hardware ───════════════════════════╮
╠════════════════════════════════════════╣
║   Apple M4 (10) @ 4.46 GHz           ║
╠════════════════════════════════════════╣
║  󰍹 Apple M4                           ║
╠════════════════════════════════════════╣
╭─── Software ───════════════════════════╮
╠════════════════════════════════════════╣
║   Darwin 26.5.2 aarch64              ║
╚════════════════════════════════════════╝</code></pre>

<h2>Ejemplo de estilo de sección (sin cajas)</h2>

<p>
  Encabezados de grupo como <code>hardware──────</code> con separadores <code>────</code>
  entre grupos, sin marco exterior:
</p>

<pre><code class="language-jsonc">{
    "layout": "custom-x",
    "custom_x": {
        "top": "",
        "bottom": "",
        "left": "",
        "right": "",
        "fill": "─",
        "padding": 0,
        "group_title": "{title}{fill}",
        "divider": "{fill}",
        "divider_between": "groups"
    }
}</code></pre>

<h2>Notas</h2>

<ul>
  <li>Las plantillas vacías (<code>""</code>) se omiten por completo — no se producen líneas en blanco.</li>
  <li>Con <code>width: "full"</code>, el respaldo de contenido para terminales pequeñas se aplica de forma coherente con los layouts clásicos.</li>
  <li>Los grupos anidados se renderizan de forma recursiva (líneas de título y filas de módulos dentro del grupo padre).</li>
  <li>El ancho de la caja es siempre al menos el de la línea más ancha entre plantillas y contenido; las filas más cortas se rellenan por dentro del borde derecho.</li>
</ul>

<h2>Relacionados</h2>

<ul>
  <li><a href="LAYOUTS.md">Layouts de xfetch</a> — layouts integrados</li>
</ul>
