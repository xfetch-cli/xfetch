<h1>Effects</h1>

<p>
  <strong>Effects</strong> are installable intro animations: they change the way the info
  appears when xfetch starts. The core renders the module lines, hands them to an effect
  binary (<code>xfetch-effect-&lt;name&gt;</code>), and plays the returned frames before
  settling on the final content. Example: the <code>decrypt</code> effect reveals each line
  from scrambled glyphs.
</p>

<p>
  Effects are <strong>opt-in</strong> — without the binary installed, xfetch renders normally.
</p>

<h2>Install</h2>

<p>From the effects repository (default: <a href="https://github.com/xfetch-cli/effects">xfetch-cli/effects</a>):</p>

<pre><code class="language-bash">xfetch effects install decrypt</code></pre>

<p>Or from a local path:</p>

<pre><code class="language-bash">xfetch effects install ./effects/decrypt</code></pre>

<p>
  Remote name installs download the published prebuilt artifact (wasm
  <code>artifact_url</code> or the per-target <code>xfetch-artifacts.json</code>
  entry) so no Rust toolchain is needed. Use <code>--prebuilt</code> to require
  a published artifact, and <code>--source</code> to build from source instead.
</p>

<p>
  <code>install --all</code> continues when one addon fails and prints a final
  list of installed, already installed and not installed addons for both
  prebuilt and <code>--source</code> installs.
</p>

<p>
  Installs and updates write an <code>.install.json</code> receipt next to the
  effect and keep the previous artifact as <code>.bak</code> for rollback.
  Updates prefer the prebuilt artifact; <code>update --source</code> rebuilds
  from the recorded source.
</p>

<p>
  The same actions are available through the unified form
  <code>xfetch addon effect &lt;action&gt;</code>. See
  <a href="CLI.md">CLI.md</a> for the complete command and JSON reference.
</p>

<p>Manage installed effects:</p>

<pre><code class="language-bash">xfetch effects list
xfetch effects list --verbose
xfetch effects info decrypt
xfetch effects search &lt;query&gt;
xfetch effects available
xfetch effects update decrypt
xfetch effects update --all
xfetch effects update --all --check
xfetch effects rollback decrypt
xfetch effects remove decrypt</code></pre>

<p>
  <code>search</code> reads the effects catalog (<code>index.json</code>),
  filters by name, description or runtime, and prints the matching install
  command. <code>available</code> lists the whole catalog, <code>--json</code>
  emits JSON, and <code>XFETCH_EFFECT_INDEX</code> overrides the catalog URL.
</p>

<p>
  After a successful install, xfetch prints the <code>"effects"</code> config
  entry, the declared capabilities and the manifest limits.
  <code>list --verbose</code> adds the manifest kind, runtime, version and
  whether the effect is enabled; <code>info</code> prints the details for one
  effect. Direct wasm files and URLs accept <code>--name</code> and
  <code>--manifest</code>; directory and repository installs use their own
  name and manifest.
</p>

<p>Binaries are stored in <code>~/.config/xfetch/effects/</code>. Use
<code>--repo &lt;url&gt;</code> (or the <code>XFETCH_EFFECT_REPO</code> env var) to install
from a fork or mirror.</p>

<h2>WebAssembly Effects</h2>

<p>
  Effects can be compiled to WebAssembly and installed exactly like native
  ones. The core detects the binary header and runs the guest in the sandbox,
  enforcing the manifest limits through wasmtime epochs. Examples include a
  Rust core module (<code>wasm-matrix</code>) and a Python component
  (<code>wasm-python-pulse</code>).
</p>

<pre><code class="language-bash">xfetch effects install ./effects/wasm-matrix
xfetch effects install ./effects/wasm-python-pulse</code></pre>

<p>
  Effects produce frames on stdout like any other plugin, so the same manifest
  and host-call rules apply. See <a href="WASM.md">WASM.md</a>.
</p>

<p>
  Pin an effect with <code>--sha256 &lt;64-hex-digest&gt;</code> from a channel
  independent of the artifact; the digest is enforced on downloaded,
  checked-in, built and direct-file wasm installs. A manifest
  <code>sha256</code> field is checked too, but it is integrity-only because
  it shares the artifact's origin. A mismatch aborts the install; an unpinned
  download is refused.
</p>

<p>
  Native effects run as ordinary processes, <strong>unsandboxed</strong>, with
  your user privileges; only wasm effects use the wasmtime sandbox.
</p>

<h2>Configuration</h2>

<pre><code class="language-jsonc">{
    "effects": [
        { "plugin": "glitch", "duration_ms": 700, "fps": 30 },
        { "plugin": "decrypt", "duration_ms": 1500, "fps": 30 }
    ]
}</code></pre>

<p>
  The <code>effects</code> value accepts a <strong>single object or a list</strong>; a list
  plays the effects in sequence. Each effect receives the same rendered lines and settles
  on them, so chaining glitch → decrypt flows seamlessly into the final fetch.
</p>

<table>
  <thead>
    <tr><th>Field</th><th>Type</th><th>Default</th><th>Description</th></tr>
  </thead>
  <tbody>
    <tr><td><code>plugin</code></td><td>string</td><td>—</td><td>Effect name (binary <code>xfetch-effect-&lt;name&gt;</code>).</td></tr>
    <tr><td><code>style</code></td><td>string</td><td>none</td><td>Effect-specific style selector, passed to the effect.</td></tr>
    <tr><td><code>duration_ms</code></td><td>number</td><td>effect default</td><td>Total animation length in milliseconds.</td></tr>
    <tr><td><code>fps</code></td><td>number</td><td>effect default</td><td>Frames per second.</td></tr>
    <tr><td><code>args</code></td><td>object</td><td>none</td><td>Free-form parameters passed to the effect.</td></tr>
    <tr><td><code>timeout_secs</code></td><td>number</td><td>30</td><td>Safety net: kills the effect process if it runs longer. Unset uses the 30 s default; <code>0</code> disables the cap.</td></tr>
  </tbody>
</table>

<h2>Writing an effect</h2>

<p>
  Effects speak the <code>xfetch-effect-api</code> protocol (see
  <a href="https://github.com/xfetch-cli/api">xfetch-cli/api</a>): read an
  <code>EffectRequest</code> from stdin (the rendered lines plus
  <code>style</code>/<code>duration_ms</code>/<code>fps</code>/<code>args</code>) and write an
  <code>EffectResponse</code> with a non-empty list of <code>{ delay_ms, lines }</code> frames.
  The last frame should reach the final content.
</p>

<p>
  Effect implementations live in <a href="https://github.com/xfetch-cli/effects">xfetch-cli/effects</a>
  (one crate per effect, binary <code>xfetch-effect-&lt;name&gt;</code>).
</p>
