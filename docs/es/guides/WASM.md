<h1>Entorno de ejecución de invitados de WebAssembly</h1>

<p>
  El soporte de WebAssembly ya no está enlazado en el binario principal de xfetch. Reside en la
  capa opcional <code>wasm</code> de
  <code>xfetch-layers/wasm</code>, que se instala bajo demanda:
</p>

<pre><code class="language-bash">xfetch install wasm
# o: xfetch layer install wasm
xfetch wasm inspect ./plugin.wasm
xfetch wasm run ./plugin.wasm --request '{"version":1,"kind":"info_provider"}'
xfetch wasm wit</code></pre>

<p>
  Los plugins, efectos, extensiones, comandos y capas instalados como
  artefactos <code>.wasm</code> conservan el mismo protocolo JSON, contrato WIT,
  manifiestos y configuración. Sin la capa de entorno de ejecución instalada, xfetch muestra un
  error claro que explica cómo instalarla. Los complementos nativos (native addons) no la necesitan.
</p>

<p>
  La referencia completa sobre creación, manifiestos, seguridad y herramientas de Wasm se encuentra en
  <code>xfetch-layers/wasm</code> (<code>docs/WASM.md</code> y su README).
</p>
