<h1>Plugins</h1>

<p>
  xfetch supports external plugins that run as separate executables. The core binary
  discovers a plugin, sends a JSON request on stdin, and reads a JSON response on
  stdout. The runtime stays in the core repository, while official plugin implementations
  live in the dedicated <strong>plugins</strong> repository.
</p>

<h2>Official Plugin Repository</h2>

<p>
  Official plugins and the full authoring guide are maintained at:
</p>

<pre><code>https://github.com/xfetch-cli/plugins</code></pre>

<p>
  Use that repository for plugin source code, plugin-specific documentation, and
  contribution guidelines.
</p>

<h2>Installation Model</h2>

<p>
  End users should install official plugins by name from the remote repository:
</p>

<pre><code class="language-bash">xfetch plugin install animate-logo
xfetch plugin install --all</code></pre>

<p>
  Remote installs use published prebuilt artifacts by default, so a fresh
  machine does not need Git or a Rust toolchain. Wasm plugins advertise
  <code>artifact_url</code> and <code>sha256</code> in their manifest; native
  plugins publish one URL and digest per target in
  <code>xfetch-artifacts.json</code>. <code>install --all</code> downloads
  every prebuilt plugin advertised by the catalog and skips plugins that are
  already installed; add <code>--force</code> to reinstall them and
  <code>--source</code> to clone and build from source instead.
</p>

<p>
  <code>install --all</code> never aborts on a single addon: it keeps going,
  and prints a final list of installed, already installed and not installed
  addons. The same summary is printed for prebuilt and <code>--source</code>
  installs.
</p>

<p>
  Use <code>--prebuilt</code> to require a published artifact: the install
  fails instead of falling back to a build. Without either flag, a catalog
  name tries the prebuilt artifact first and only builds when no artifact is
  published for this platform.
</p>

<p>
  Install from a custom repository with <code>--repo</code> (or <code>-r</code>),
  or point the default remote somewhere else with the
  <code>XFETCH_PLUGIN_REPO</code> environment variable. Custom repositories
  without published artifacts keep the source-build flow:
</p>

<pre><code class="language-bash">xfetch plugin install my-plugin --repo https://github.com/user/plugins.git
XFETCH_PLUGIN_REPO=https://github.com/user/plugins.git xfetch plugin install my-plugin</code></pre>

<p>
  Local sources are searched under the working directory, <code>plugins/</code>
  and the repositories' nested layouts; <code>XFETCH_PLUGIN_DEV_DIR</code> adds
  an extra development directory to that search path.
</p>

<p>
  Every successful install writes an <code>.install.json</code> receipt next to
  the plugin. It records the version, source, repository and artifact hash used
  by <code>update</code>. Updates prefer the published prebuilt artifact and
  keep the previous binary as <code>.bak</code> for <code>rollback</code>;
  <code>update --source</code> rebuilds from the recorded source instead.
</p>

<p>
  The same actions are available through the unified form
  <code>xfetch addon plugin &lt;action&gt;</code>. See
  <a href="CLI.md">CLI.md</a> for the complete command and JSON reference.
</p>

<h2>Manage installed plugins</h2>

<pre><code class="language-bash">xfetch plugin list
xfetch plugin list --verbose
xfetch plugin info &lt;name&gt;
xfetch plugin update &lt;name&gt;
xfetch plugin update --all
xfetch plugin update --all --check
xfetch plugin rollback &lt;name&gt;
xfetch plugin search &lt;query&gt;
xfetch plugin available
xfetch plugin remove &lt;name&gt;</code></pre>

<p>
  <code>search</code> reads the repository catalog (<code>index.json</code>),
  filters by name, description, kind or runtime, and prints the matching
  install command. <code>available</code> is an alias with an empty query, and
  <code>--json</code> emits machine-readable results. Set
  <code>XFETCH_PLUGIN_INDEX</code> to use a local file or a fork's catalog.
</p>

<p>
  After a successful install, xfetch prints the configuration snippet required
  to enable the plugin, plus the declared capabilities and limits.
  <code>list --verbose</code> adds the manifest kind, runtime, version,
  capabilities and whether the plugin is currently enabled. <code>info</code>
  prints the same details for one installed plugin.
</p>

<p>
  Direct wasm files and URLs accept <code>--name &lt;name&gt;</code> to
  override the installed name and <code>--manifest &lt;file&gt;</code> to
  attach a sidecar manifest. These options do not apply to directory or
  repository installs, which already provide their own name and manifest.
</p>

<h2>WebAssembly Plugins</h2>

<p>
  A plugin can be a WebAssembly artifact instead of a native executable. The
  core detects wasm binaries by their header, runs them in a sandboxed wasmtime
  runtime and keeps the same JSON protocol, so configuration, listing and
  timeouts behave identically. Wasm plugins can be written in Rust, Python,
  Go, C and other languages that target <code>wasm32-wasip1</code> or the
  component model.
</p>

<pre><code class="language-bash">xfetch plugin install ./plugins/wasm-pacman
xfetch plugin install https://example.com/releases/plugin.wasm
xfetch plugin install https://example.com/releases/plugin.wasm --sha256 &lt;64-hex-digest&gt;
xfetch wasm inspect ~/.config/xfetch/plugins/xfetch-plugin-wasm-pacman.wasm
xfetch wasm run ./plugin.wasm --request '{"version":1,"kind":"info_provider"}'</code></pre>

<p>
  Capabilities (HTTP, processes, filesystem, environment) and limits are
  declared in a manifest next to the artifact. See
  <a href="WASM.md">WASM.md</a> for the full reference and the example
  plugins.
</p>

<blockquote>
  <strong>Artifact integrity:</strong> pass <code>--sha256 &lt;hex&gt;</code>
  from a channel independent of the artifact (release notes, a signed
  announcement, a digest you computed yourself) to pin a plugin. A
  manifest-supplied <code>"sha256"</code> is integrity-only: it shares the
  artifact's origin, so it detects corruption but cannot protect against a
  repository that changes both the artifact and the manifest. A mismatch
  aborts the install before anything is written, and <code>--sha256</code> is
  enforced on every wasm install path (downloaded, checked-in, built and
  direct file). Remote URL installs require a digest: when neither
  <code>--sha256</code> nor the manifest supplies one, the download is
  refused. Manifest build commands run unsandboxed and ask for confirmation;
  <code>XFETCH_ALLOW_BUILD=1</code> allows them non-interactively.
</blockquote>

<blockquote>
  <strong>Sandbox boundary:</strong> wasm guests run inside the wasmtime
  sandbox with deny-by-default capabilities. Native plugins execute as
  ordinary processes, <strong>unsandboxed</strong>, with the full privileges
  of your user. Install native plugins only from sources you trust.
</blockquote>

<blockquote>
  <strong>Timeouts:</strong> wasm guests do not use
  <code>with_timeout</code> worker threads (not available on
  <code>wasm32-wasip1</code>); the runtime enforces the deadline through
  wasmtime epochs, using the manifest <code>timeout_ms</code> or the config
  <code>timeout_secs</code> value.
</blockquote>

<h2>Configuration</h2>

<p>
  Plugins are configured in the main config file. The <code>plugin</code> value can be a
  short name or a full path to an executable.
</p>

<pre><code class="language-jsonc">{
  "logo_animation": {
    "plugin": "animate-logo",
    "style": "frame",
    "fps": 6,
    "duration_ms": 8000,
    "loop": true,
    "frames_path": "~/.config/xfetch/logos/fox.txt"
  }
}
</code></pre>

<p>
  For the <code>frame</code> style, <code>frames_path</code> can be a single file whose
  frames are separated by a line containing <code>===</code>, or an array of files (one
  per frame). Other <code>style</code> values include <code>sweep</code> (default),
  <code>wave</code>, <code>rainbow</code>, <code>sparkle</code>, <code>breathing</code>,
  and <code>none</code>.
</p>

<blockquote>
  <strong>Note:</strong> <code>duration_ms</code> and <code>loop</code> only apply to the
  one-shot animation (daemon mode off). With <code>"daemon": true</code> the animation
  loops indefinitely and these fields are ignored. See <a href="DAEMON.md">DAEMON.md</a>.
</blockquote>

<h2>Timeouts</h2>

<p>
  Every plugin declares its own runtime budget in its code via
  <code>xfetch_plugin_api::with_timeout</code> — this is the primary control
  and is required by the official plugin standard (enforced in CI).
  Plugins respond with fallback lines when the budget elapses, so the core
  always gets a response.
</p>

<p>
  As a safety net for uncooperative or third-party plugins, the core kills the
  plugin process after a deadline set in the config (<code>timeout_secs</code>);
  when the field is unset the core applies a 30 s default, and <code>0</code>
  disables the cap entirely.
</p>

<pre><code class="language-jsonc">{
  "info_plugins": [
    { "plugin": "weather", "timeout_secs": 20 }
  ],
  "logo_animation": {
    "plugin": "animate-logo",
    "timeout_secs": 10
  }
}
</code></pre>

<h2>Protocol</h2>

<p>
  xfetch communicates with plugins using JSON over stdin/stdout. The request includes
  the plugin kind plus any plugin-specific arguments. The response returns either
  rendered lines or animation frames.
</p>

<pre><code class="language-json">{
  "version": 1,
  "kind": "logo_animation",
  "lines": ["__  __", " \\ \\/ /"],
  "args": {
    "fps": 12,
    "duration_ms": 1200,
    "loop": false
  }
}
</code></pre>

<pre><code class="language-json">{
  "frames": [
    {
      "delay_ms": 80,
      "lines": ["__  __", " \\ \\/ /"]
    }
  ]
}
</code></pre>

<h2>Plugin Catalog &amp; Docs</h2>

<p>
  All official plugins, their documentation, and the development guide are maintained in the
  <a href="https://github.com/xfetch-cli/plugins">xfetch-cli/plugins</a> repository:
</p>

<ul>
  <li>Plugin catalog &amp; reference: <a href="https://github.com/xfetch-cli/plugins">github.com/xfetch-cli/plugins</a></li>
  <li>Plugin development guide: <a href="https://github.com/xfetch-cli/plugins/blob/main/docs/README.md">docs/README.md</a></li>
  <li>Shared plugin API crate: <a href="https://github.com/xfetch-cli/api">github.com/xfetch-cli/api</a></li>
</ul>

<h2>Plugin Licensing</h2>

<p>
  First-party plugins are licensed under GPL-3.0-only. Plugins that are not
  authored by xscriptor may use their own licenses under the addon exception
  in the <a href="https://github.com/xfetch-cli/xfetch/blob/main/LICENSE">core LICENSE</a>.
  A GPL-3.0-only compatible license is recommended.
</p>
