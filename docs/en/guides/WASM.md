<h1>WebAssembly Guest Runtime</h1>

<p>
  WebAssembly support is no longer linked into the xfetch core binary. It lives
  in the optional <code>wasm</code> layer from
  <code>xfetch-layers/wasm</code>, installed on demand:
</p>

<pre><code class="language-bash">xfetch install wasm
# or: xfetch layer install wasm
xfetch wasm inspect ./plugin.wasm
xfetch wasm run ./plugin.wasm --request '{"version":1,"kind":"info_provider"}'
xfetch wasm wit</code></pre>

<p>
  Plugins, effects, extensions, commands and layers installed as
  <code>.wasm</code> artifacts keep the same JSON protocol, WIT contract,
  manifests and config. Without the runtime layer installed, xfetch reports a
  clear error explaining how to install it. Native addons do not need it.
</p>

<p>
  The full Wasm authoring, manifest, security and tooling reference lives in
  <code>xfetch-layers/wasm</code> (<code>docs/WASM.md</code> and its README).
</p>
