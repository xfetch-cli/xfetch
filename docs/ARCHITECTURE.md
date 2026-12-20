<h1>Architecture and Programming Model</h1>

<p>
  This page defines the architectural model of the <strong>xfetch</strong> core
  binary and maps the current source layout. It is the reference for deciding
  where new code belongs and for keeping files small and responsibility-focused
  as the application grows.
</p>

<h2>Architectural Constitution</h2>

<p>
  These rules are intentionally strict. If a change needs an exception, record
  it here and add a follow-up item instead of hiding it in code.
</p>

<ol>
  <li>
    <strong>Capability first, syntax second.</strong> Top-level folders under
    <code>src/</code> own one capability (<code>config</code>,
    <code>info</code>, <code>ui</code>, <code>addons</code>,
    <code>wasm</code>, <code>update</code>, <code>cli</code>,
    <code>cli/tui</code>, ...). Inside a capability, split by feature or
    responsibility (<code>app/keys/editor</code>, <code>fields/draft</code>,
    <code>preview/policy</code>), never by syntax layer.
  </li>
  <li>
    <strong>One responsibility per file; short files by default.</strong>
    Aim for each file to have a maximum of 200-300 lines; ideally, keep files
    below 100 lines when a cohesive split is natural. A file that exceeds that
    size&mdash;or that combines distinct workflows&mdash;should become a folder
    with a small <code>mod.rs</code> facade and focused submodules. Tests live
    next to the module in <code>tests.rs</code> or <code>tests/</code>.
  </li>
  <li>
    <strong><code>mod.rs</code> is a facade.</strong> It declares submodules and
    re-exports the narrow crate-internal surface other modules need. It keeps
    wiring and tiny glue, not business logic.
  </li>
  <li>
    <strong>Visibility is a boundary.</strong> Default to private. Use
    <code>pub(super)</code> for parent/sibling helpers and
    <code>pub(crate)</code> only for the actual internal API. Do not widen
    visibility just because the crate is binary-only.
  </li>
  <li>
    <strong>Dependencies point inward.</strong> Expected direction:
    <code>main -&gt; cli -&gt; application/command modules -&gt; domain and
    infrastructure</code>. Lower layers (<code>config</code>, <code>info</code>,
    <code>addons</code>, <code>wasm</code>, <code>update</code>) must not depend
    on <code>cli</code>/<code>cli::tui</code> or presentation helpers.
  </li>
  <li>
    <strong>Model, I/O and rendering are separated.</strong>
    <code>config</code> models and loads configuration without printing;
    <code>info</code> collects probes into <code>Info</code> without terminal
    formatting; <code>ui</code> renders <code>Info + Config</code>; <code>cli</code>
    parses and dispatches. In the TUI, <code>App</code> holds state, key handlers
    mutate it, and draw renders from state. <code>PreviewCache</code> is the one
    explicit probe/cache boundary in the preview path.
  </li>
  <li>
    <strong>Errors funnel through one type.</strong> Modules return
    <code>Result&lt;T, String&gt;</code> or domain results; command handlers map
    them to <code>XFetchError</code> with stable exit codes
    (<code>src/error.rs</code>). Domain/UI helpers do not call
    <code>process::exit</code>.
  </li>
  <li>
    <strong>Platform details stay at platform edges.</strong> OS-specific
    <code>cfg</code> code belongs under <code>info/platform/</code>,
    <code>ui/win_daemon/</code>, <code>ui/daemon.rs</code>, <code>ui/live/</code>,
    <code>cli/tui/platform/</code>, <code>update/platform/</code> and
    <code>subprocess.rs</code>. Config and domain logic remain portable.
  </li>
  <li>
    <strong>Addon families share infrastructure.</strong> Catalog, prebuilt
    artifacts, receipts, reports, models and update logic live in
    <code>src/addons/</code>; <code>plugins</code>, <code>effects</code>,
    <code>extensions</code>, <code>commands</code> and <code>layers</code> own
    their runtime and family-specific discovery/install details.
  </li>
  <li>
    <strong>Security boundaries are explicit.</strong> Native addons are
    unsandboxed and trusted; wasm addons are deny-by-default under manifest
    capabilities/limits; remote installs validate names/URLs, use isolated
    temporary directories and atomic writes; network and subprocess calls are
    bounded with process-tree timeouts.
  </li>
  <li>
    <strong>Features are additive.</strong> <code>wasm</code> and <code>update</code>
    remain optional Cargo features; keep
    <code>cargo check --no-default-features</code> working for new optional code.
  </li>
  <li>
    <strong>Tests travel with the code.</strong> Unit tests stay beside the
    module; user-visible contracts get CLI or wasm integration tests in
    <code>tests/</code>. Refactors keep the full gate green.
  </li>
</ol>

<h3>Known Debt to Pay Down</h3>

<ul>
  <li><code>src/themes/mod.rs</code> calls <code>crate::cli::jsonc_edit</code>;
    JSONC editing belongs in shared infrastructure.</li>
  <li><code>src/ui/nodes.rs</code> imports <code>crate::info::format</code>;
    formatting should move to presentation or a shared value-format module.</li>
  <li><code>src/ui/</code> mixes drawing with daemon/live runtime loops
    (<code>daemon.rs</code>, <code>live/</code>, <code>pidfile.rs</code>).</li>
  <li><code>src/runtime.rs</code> stores global flags in a <code>OnceLock</code>;
    new code should prefer explicit context where practical.</li>
  <li>The crate is binary-only (<code>src/main.rs</code> declares modules); a
    <code>lib.rs</code> with a narrow surface would enable integration tests and
    stricter visibility.</li>
  <li>Family installers still repeat parts of the source/prebuilt/wasm flow;
    share more through <code>src/addons/install.rs</code> and
    <code>prebuilt.rs</code>.</li>
  <li>JSONC array editing preserves comments, but reorder/append edge cases and
    unusual nested fallbacks can drop formatting or reassign comments.</li>
</ul>

<h2>Core Module Map</h2>

<pre><code>src/
├── main.rs                  thin entrypoint: parse CLI, call cli::run
├── error.rs                 XFetchError + stable exit codes + exit_on_error
├── runtime.rs               process-wide flags: log level/json, offline, colors
├── cli/
│   ├── mod.rs               Context + module wiring
│   ├── dispatch.rs          subcommand dispatch and early-exit flags
│   ├── args/                clap derive definitions (root, config, addons, misc)
│   ├── addon_cmd/           unified addon install/update/manage handlers
│   ├── backup_cmd/, backup_restore/   config backup and restore
│   ├── config_cmd/          config get/set/validate/print/edit
│   ├── doctor/              diagnostics, checks, benchmark, platform info
│   ├── fetch/               default fetch command and output modes
│   ├── template/            template parser/renderer
│   ├── theme_cmd/           theme management commands
│   ├── tui/                 interactive configuration editor (see below)
│   ├── jsonc_edit.rs        comment-preserving JSONC edits
│   └── output.rs, overrides.rs, settings.rs, share.rs, ... handlers
├── config/
│   ├── mod.rs               facade + path helpers
│   ├── model.rs             Config, ModuleConfig, addon structs, overrides
│   ├── load.rs              JSONC load, theme merge, config providers, cache
│   └── generate.rs          starter config generation
├── info/
│   ├── mod.rs, types.rs, collect.rs   Info model and parallel probe pipeline
│   ├── hardware.rs, software.rs, system.rs
│   ├── extra/               extended sinf probes and formatters
│   │   ├── mod.rs, util.rs, cpu.rs, virtualization.rs, cgroup.rs, disk.rs,
│   │   ├── network.rs, power.rs, sensors.rs
│   │   └── inventory/       firmware.rs, memory.rs, pci.rs, displays.rs, storage.rs
│   ├── format/              byte/row/value formatting helpers
│   └── platform/            linux/, macos/, windows/, shared/
├── ui/
│   ├── mod.rs, public.rs    UI facade / entrypoints
│   ├── draw.rs              fetch render pipeline (logo, content, effects)
│   ├── nodes.rs             Info + Config -&gt; RenderNode tree
│   ├── layout.rs            built-in layout dispatch
│   ├── renders/             classic/compact/minimal renderers
│   ├── custom_x/            custom-x template engine and renderer
│   ├── logo/                ASCII/image loading, style, print, frames
│   ├── image/               kitty graphics path and transfer helpers
│   ├── print/               terminal writer, frames, output, daemon output
│   ├── frames.rs            animation frame file loading
│   ├── daemon.rs, live/, pidfile.rs, win_daemon/   daemon runtimes
│   └── x.rs                 path expansion and default ASCII art
├── addons/                  shared addon infrastructure
│   ├── model/               AddonKind, AddonEntry, runtime, snippets
│   ├── catalog.rs           remote index search/available + layer routing
│   ├── prebuilt.rs          xfetch-artifacts.json / artifact_url resolution
│   ├── install.rs           direct wasm/URL installs, name inference
│   ├── receipt.rs           .install.json receipts
│   ├── report.rs            install --all report and guidance
│   └── update/              update/check/rollback/install_all/receipt helpers
├── plugins/  effects/  extensions/  commands/  layers/
│   └── install/manage/run (+ runner/hooks/types as needed)
├── wasm/
│   ├── detect.rs, inspect.rs, policy.rs, manifest/
│   ├── engine.rs, host/     sandboxed wasmtime runtime and host calls
│   ├── runner/              component/core guest dispatch
│   └── install/             artifact plan/download/build/install
├── update/
│   ├── flow.rs, github.rs, version.rs, receipt.rs
│   ├── install/, platform/, provenance/, signature.rs
├── themes/                  theme list/set/remove/policy
├── logos.rs                 logo catalog fetch/validation
├── cache.rs                 JSON disk cache (packages, public IP)
├── atomic_fs.rs, hash.rs, net.rs, subprocess.rs, install_support.rs
└── templates/               embedded config template</code></pre>

<h2>TUI Architecture (<code>src/cli/tui</code>)</h2>

<p>
  The TUI keeps state, event handling, drafts and a policy-controlled preview
  in short files grouped by interaction area:
</p>

<pre><code>src/cli/tui/
├── mod.rs                 CLI surface (--tui/--config validation) + run
├── app/
│   ├── mod.rs             App state, run/event loop, draw, help overlay
│   ├── state.rs           construction, context load/restore, theme choices
│   ├── save.rs            dirty detection, save orchestration, base refresh
│   ├── keys/
│   │   ├── mod.rs         handle_key dispatch + paste/filter entry
│   │   ├── confirm.rs     unsaved-changes confirmation and quit flow
│   │   ├── filter.rs      filter editing, palette, menu jump, refresh
│   │   ├── navigation.rs  back/move, main adjustments, preview_addons
│   │   ├── toggle.rs      addon/module toggles, detail/resources open
│   │   ├── modules.rs     module rows movement, groups, share toggles
│   │   ├── describe.rs    command/layer describe
│   │   └── editor/
│   │       ├── mod.rs     editor open for fields/addons/layers
│   │       ├── detail.rs  detail toggle/adjust behavior
│   │       └── apply.rs   editor key handling and validation/apply
│   └── menu/
│       ├── mod.rs         cursors, visible rows, palette rows
│       ├── filter.rs      menu lengths, filter matching, index mapping
│       ├── palette.rs     command palette actions
│       ├── text.rs        main/module/share/resource rows
│       └── addons.rs      plugin/effect/extension/layer/command rows
├── fields/
│   ├── mod.rs             facade + top-level FIELDS list
│   ├── enums.rs           Field, Cursor, Menu
│   ├── targets.rs         advanced/logo/custom_x/addon/layer/editor targets
│   ├── editor.rs          cursor-aware single-line editor + undo/paste/display
│   └── draft/
│       ├── mod.rs         ConfigDraft state, dirty set, apply/extras
│       ├── advanced.rs    advanced field text/set/cycle/apply/value
│       ├── logo.rs        logo fields text/set/cycle/apply/value
│       ├── custom_x.rs    custom_x field mapping/values
│       └── helpers.rs     parsing, cycling, value helpers
├── addons/
│   ├── mod.rs             AddonItem/AddonState, discovery from disk
│   ├── plugins.rs         plugin activation/options
│   ├── effects.rs         effect activation/options/value list
│   ├── extensions.rs      extension activation/options
│   ├── layers.rs          layer hook/args/timeout draft state
│   └── values.rs          extras/JSONC updates, option parsers
├── modules/
│   ├── mod.rs             ModulePlan, core/plugin keys, public surface
│   ├── edit.rs            toggle, move, group/indent/outdent operations
│   └── tree.rs            rows, append extras, filter tree
├── preview/
│   ├── mod.rs             PreviewCache: probe cache, logo/image cache, render
│   ├── compose.rs         arrangement/styles and ANSI composition
│   ├── policy.rs          preview execution policy (disables side effects)
│   └── signature.rs       logo/frame cache signatures
├── save.rs                JSONC-preserving write + validation + atomic
├── logo.rs                TUI logo loader (configured/default/frames/placeholder)
├── style.rs               per-module style overrides merged over themes
├── draw.rs                screen layout and ANSI fitting
└── platform/              terminal session, panic restore, bracketed paste, widths</code></pre>

<p>
  TUI rules: <code>App</code> is the single mutable state; key handlers mutate
  state or call explicit service boundaries; <code>PreviewCache</code> owns the
  probe/disk-cache boundary and its policy disables effects, config providers,
  animations, daemons and layer hooks (only <code>preview_addons</code> may run
  info plugins); drafts (<code>ConfigDraft</code>, <code>AddonState</code>,
  <code>ModuleStyleState</code>, <code>ModulePlan</code>) avoid writing
  untouched values; save emits changed fields and refreshes <code>base</code>;
  terminal specifics stay in <code>platform/</code>.
</p>

<h2>Startup and Data Flow</h2>

<ol>
  <li><code>main</code> parses the CLI (<code>cli::args</code>) and calls
    <code>cli::dispatch::run</code>.</li>
  <li>Dispatch handles early exits and commands. Normal fetch loads config:
    defaults -&gt; config file -&gt; theme -&gt; config providers -&gt; CLI
    overrides -&gt; layer <code>pre_fetch</code> hooks.</li>
  <li><code>Info::with_config</code> runs only probes needed by configured
    modules; sinf containers, packages, IP, plugins and extended probes run
    concurrently where independent, with the bounded cache for packages and
    public IP.</li>
  <li><code>ui</code> builds render nodes from <code>Info + Config</code>,
    renders layouts/logo, runs <code>post_render</code> hooks and
    effects/animations when enabled, and prints.</li>
  <li>Addon commands resolve catalogs, prefer prebuilt artifacts, fall back to
    source/wasm plans, write artifacts and receipts atomically.</li>
  <li><code>xfetch --tui</code> loads the raw config, applies theme/drafts for
    preview with side effects disabled, and saves precise JSONC updates
    atomically.</li>
</ol>

<h2>Adding Code: Checklist</h2>

<ul>
  <li>Put new behavior in the owning capability folder; create a feature
    subfolder and <code>mod.rs</code> facade when a file would exceed roughly
    300 lines or mix workflows.</li>
  <li>Re-export only the narrow crate-internal surface callers need.</li>
  <li>Add unit tests beside the module and CLI/wasm integration tests for
    user-visible contracts.</li>
  <li>Keep platform <code>cfg</code> at platform edges.</li>
  <li>Do not add dependencies from lower layers to <code>cli</code>/<code>ui</code>
    or duplicate addon lifecycle logic.</li>
  <li>Update documentation (English) and the context architecture document
    when contracts or structure change.</li>
  <li>Run <code>cargo fmt --all -- --check</code>,
    <code>cargo clippy --all-targets -- -D warnings</code>,
    <code>cargo test --all-targets</code> and
    <code>cargo audit --deny warnings</code> before claiming completion.</li>
</ul>

<h2>Related Documents</h2>

<ul>
  <li><a href="CLI.md">CLI.md</a></li>
  <li><a href="CONFIGURATION.md">CONFIGURATION.md</a></li>
  <li><a href="PLUGINS.md">PLUGINS.md</a>, <a href="EFFECTS.md">EFFECTS.md</a>,
    <a href="EXTENSIONS.md">EXTENSIONS.md</a>, <a href="LAYERS.md">LAYERS.md</a>,
    <a href="WASM.md">WASM.md</a></li>
</ul>
