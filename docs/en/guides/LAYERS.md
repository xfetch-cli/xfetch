<h1>Layers</h1>

<p>
  Layers are complete, installable features for xfetch. A layer can provide one
  or more top-level commands and, when enabled, transform the fetch pipeline.
  Layers are invoked directly as <code>xfetch &lt;name&gt; [args...]</code>,
  without the <code>run</code> prefix used by command addons.
</p>

<p>
  Built-in xfetch subcommands always win. Global flags must come before the
  layer name: <code>xfetch --json demo ...</code>. Flags after the layer name
  are passed to the layer.
</p>

<h2>Installation</h2>

<pre><code class="language-bash">xfetch layer install &lt;name&gt;
xfetch layer install ./layers/my-layer
xfetch layer install ./my-layer
xfetch layer install https://example.com/releases/layer.wasm --sha256 &lt;64-hex-digest&gt;
xfetch layer install my-layer --repo https://github.com/user/layers.git</code></pre>

<p>
  The installer accepts a catalog name, a local layer directory, a direct
  native executable, a direct wasm file or a URL. Directory sources build
  native layers with Cargo or install a wasm artifact when
  <code>xfetch-layer.json</code> declares one. A layer repository may keep the
  source at its root, so one repository can be one installable bundle with
  several features. Wasm layer manifests should use
  <code>"kind": "layer"</code>. Installed layers live in
  <code>~/.config/xfetch/layers/</code> as
  <code>xfetch-layer-&lt;name&gt;</code> (or <code>.wasm</code>).
</p>

<p>
  The unified form is <code>xfetch addon layer &lt;action&gt;</code>. All addon
  management actions are available:
</p>

<pre><code class="language-bash">xfetch layer list
xfetch layer list --verbose
xfetch layer info &lt;name&gt;
xfetch layer search &lt;query&gt;
xfetch layer available
xfetch layer update &lt;name&gt;
xfetch layer update --all
xfetch layer update --all --check
xfetch layer rollback &lt;name&gt;
xfetch layer remove &lt;name&gt;</code></pre>

<p>
  Official layers are discovered through the central
  <a href="https://github.com/xfetch-layers/catalog">xfetch-layers/catalog</a>
  routing catalog. A bare name is resolved in route order, with
  <code>dev</code> first: the core reads each category <code>index.json</code>
  in order and installs from the matching category repository. Use
  <code>--repo</code> to bypass routing for one install.
</p>

<pre><code class="language-bash">xfetch layer install git-context
xfetch layer install git-context --repo https://github.com/xfetch-layers/dev.git
XFETCH_LAYER_INDEX=./index.json xfetch layer install git-context</code></pre>

<p>
  <code>XFETCH_LAYER_REPO</code> is the fallback repository used when routing
  finds no match; <code>XFETCH_LAYER_INDEX</code> overrides the central routing
  catalog with a URL or local path; <code>XFETCH_LAYER_DEV_DIR</code> adds a
  development lookup directory. <code>--offline</code> blocks catalog and
  remote installs.
</p>

<p>
  Catalog installs and <code>xfetch layer update</code> prefer a published
  prebuilt artifact over compiling from source. Native layers advertise one URL
  and SHA-256 per target in <code>xfetch-artifacts.json</code>; wasm layers
  advertise <code>artifact_url</code> and <code>sha256</code> in
  <code>xfetch-layer.json</code>. Both files are read from the repository
  (or the catalog entry <code>ref</code>), and the artifact is verified before
  installation. Use <code>--prebuilt</code> to require a prebuilt artifact
  instead of falling back to a source build, or <code>--source</code> to
  rebuild from source even when an artifact is available. The same
  <code>--source</code> flag applies to <code>layer update</code> and
  <code>install --all</code>.
</p>

<p>
  Each installed layer owns its own help. <code>xfetch layer install --help</code>
  documents the core install surface; <code>xfetch &lt;layer&gt; --help</code>
  is passed to the layer.
</p>

<h2>Running a Layer</h2>

<pre><code class="language-bash">xfetch demo
xfetch demo hello
xfetch demo --flag value
xfetch --json demo hello</code></pre>

<p>
  The core sends a JSON request on stdin and prints the response
  <code>stdout</code>. Native layers also receive the command arguments as
  process arguments. With <code>--json</code>, the core wraps the result as
  <code>{schema_version, layer, args, exit_code, stdout, stderr, render}</code>.
  A non-zero <code>exit_code</code> is propagated as the xfetch exit code.
  Command arguments are UTF-8; the CLI parser rejects non-UTF-8 argv.
</p>

<p>
  The response can ask the core to render the output through the configured
  layout and logo:
</p>

<pre><code class="language-json">{
  "exit_code": 0,
  "stdout": "repo: owner/repo\nauthor: owner\n",
  "stderr": "",
  "render": true
}</code></pre>

<h2>Fetch Hooks</h2>

<p>
  Layers can modify xfetch behavior through two opt-in hooks. Install a layer
  first, then list it under <code>layers</code> in the config:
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

<ul>
  <li><code>pre_fetch</code> runs after the theme, config providers and CLI overrides, before probes and rendering. The layer receives the resolved <code>config</code> and can return a replacement config: modules, layout, colors, labels, formats, icons, plugins, effects, logo and so on.</li>
  <li><code>post_render</code> runs after the content lines are rendered, before intro effects and printing. The layer receives <code>lines</code> and can return replacement lines.</li>
</ul>

<p>
  Hooks run in config order. A hook that fails or returns an invalid payload is
  reported on stderr and skipped; it never aborts the fetch. The core keeps the
  user's <code>layers</code> list, <code>--no-color</code>,
  <code>--offline</code> and <code>--no-cache</code> settings authoritative, so
  a pre-fetch layer cannot re-enable network access or disable itself.
</p>

<p>
  <code>pre_fetch</code> runs for the normal fetch and its output modes
  (<code>--json</code>, <code>--get</code>, templates and daemon modes,
  including live-daemon reloads). <code>post_render</code> applies only to the
  normal text draw. Neither hook runs for <code>--share</code>, the TUI
  preview or <code>xfetch run --render</code>.
</p>

<h2>Protocol</h2>

<p>
  Layers use protocol version <code>1</code> and <code>kind: "layer"</code>.
  Every operation returns one JSON object:
</p>

<pre><code class="language-json">{
  "version": 1,
  "kind": "layer",
  "layer": "demo",
  "operation": "command",
  "command": "demo",
  "argv": ["hello"],
  "cwd": "/home/user/project",
  "env": {},
  "args": null,
  "config": null,
  "lines": null,
  "admin": null
}</code></pre>

<pre><code class="language-json">{
  "exit_code": 0,
  "stdout": "hello\n",
  "stderr": "",
  "render": false,
  "config": null,
  "lines": null
}</code></pre>

<p>
  Operations are <code>command</code>, <code>describe</code>,
  <code>pre_fetch</code> and <code>post_render</code>. The
  <code>describe</code> operation returns
  <code>{name, version, kind, description, usage, commands, hooks, options}</code>.
  Native layers can also read <code>XFETCH_LAYER</code>,
  <code>XFETCH_LAYER_OPERATION</code>, <code>XFETCH_LAYER_COMMAND</code> and
  <code>XFETCH_VERSION</code>.
</p>

<h2>WebAssembly Layers</h2>

<p>
  Wasm layers are detected by their header and run under the manifest policy.
  Capabilities are deny-by-default. Use the <code>layer</code> world in
  <code>xfetch:runtime@0.1.0</code> for component guests, or the JSON
  stdin/stdout contract for <code>wasm32-wasip1</code> core modules. See
  <a href="WASM.md">WASM.md</a> and the API <code>layer-sdk.md</code>.
</p>

<h2>Security</h2>

<ul>
  <li>Native layers run unsandboxed with your user privileges; install layers you trust.</li>
  <li>Wasm layers are sandboxed by their manifest capabilities and limits.</li>
  <li>Commands are available after install; hooks only run when explicitly listed in <code>layers</code>.</li>
  <li>Hook output is validated before it replaces the config or the rendered lines.</li>
</ul>
