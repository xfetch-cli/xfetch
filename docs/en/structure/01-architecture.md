# 01 Architecture and programming model

This chapter defines the architectural model of the **xfetch** core binary
and the structure every change follows. It is the reference for deciding where
new code belongs and for keeping files small and responsibility-focused as the
application grows. The [Target Structure Model](#target-structure-model)
below is the model every new module, refactor, and cleanup must follow; the
current tree converges to it progressively.

## Current baseline

- The crate is binary-only: `xfetch-cli` produces the `xfetch` binary from
  `src/main.rs`, uses Rust edition 2024, sets MSRV 1.98.0, and enables
  `default = ["update"]`.
- At this revision the tree holds 1242 `.rs` files, and every file is at or
  under the 100-line target. No size exception is currently recorded.
- Guest runtimes are external layers. The core keeps the generic
  `src/addons/runtime/` seam (installed layer-manifest discovery, the
  `xfetch-runtime/1` JSON provider protocol, and provider operations). The
  WebAssembly engine, WIT, manifests, policy, and `wasm` tooling live in
  `xfetch-layers/wasm`. The core has no `wasmtime` dependency, no `wasm`
  Cargo feature, and no static `wasm` subcommand.
- `update` remains a Cargo feature, enabled by default.

## Architectural Constitution

These rules are intentionally strict. If a change needs an exception, record
it in this chapter and add a follow-up item instead of hiding it in code.

1. **Capability first, syntax second.** Top-level folders under `src/` own one
   capability (`config`, `info`, `ui`, `addons`, `update`, `cli`, `cli/tui`,
   ...). Inside a capability, split by feature or responsibility
   (`app/keys/editor`, `fields/draft`, `preview/policy`), never by syntax
   layer.

2. **One responsibility per file; 100-line target by default.** Keep each file
   at a maximum of 100 lines of logic/functions. A file that crosses 100
   lines, or that mixes distinct responsibilities, must become a folder with
   the same name: `foo.rs` becomes `foo/mod.rs` plus focused child files. Only
   unavoidable boilerplate (imports, derive/Clap declarations, tables or
   generated data) is allowed to exceed 100 lines, and the exception is
   recorded. Tests live next to the module in `tests.rs` or `tests/`.

3. **Recursive responsibility split; depth follows need.** If a child file
   grows again, repeat the same move inside that folder: `foo/bar.rs` becomes
   `foo/bar/mod.rs` plus responsibility-focused children. There is no fixed
   depth limit; nested subfolders appear only when splitting a real file or
   responsibility, never pre-created empty levels. Folder names describe the
   responsibility or subresponsibility (`probe`, `parse`, `render`, `install`,
   `manage`, `run`, `receipt`, ...), not generic catch-alls.

4. **`mod.rs` is a facade.** It declares submodules and re-exports the narrow
   crate-internal surface other modules need. It keeps wiring and tiny glue,
   not business logic.

5. **Visibility is a boundary.** Default to private. Use `pub(super)` for
   parent/sibling helpers and `pub(crate)` only for the actual internal API.
   Do not widen visibility just because the crate is binary-only.

6. **Dependencies point inward.** Expected direction:
   `main -> cli -> application/command modules -> domain and infrastructure`.
   Lower layers (`config`, `info`, `addons`, `update`) must not depend on
   `cli`/`cli::tui` or presentation helpers.

7. **Model, I/O and rendering are separated.** `config` models and loads
   configuration without printing; `info` collects probes into `Info` without
   terminal formatting; `ui` renders `Info + Config`; `cli` parses and
   dispatches. In the TUI, `App` holds state, key handlers mutate it, and
   `draw` renders from state. `PreviewCache` is the one explicit probe/cache
   boundary in the preview path.

8. **Errors funnel through one type.** Modules return `Result<T, String>` or
   domain results; command handlers map them to `XFetchError` with stable
   exit codes (`src/error.rs`). Domain/UI helpers do not call `process::exit`.

9. **Platform details stay at platform edges.** OS-specific `cfg` code belongs
   under `info/platform/`, `ui/daemon/`, `ui/live/`, `ui/win_daemon/`,
   `ui/pidfile.rs`, `ui/terminal/`, `addons/install/platform/`, `cli/tui/platform/`, `update/platform/`,
   `update/provenance/` and `subprocess/`. Config and domain logic remain
   portable.

10. **Addon families share infrastructure.** Catalog, prebuilt artifacts,
    receipts, reports, models and update logic live in `src/addons/`;
    `plugins`, `effects`, `extensions`, `commands` and `layers` own their
    runtime and family-specific discovery/install details. Guest execution
    goes through the generic `src/addons/runtime/` seam; the core never links a
    concrete guest engine.

11. **Security boundaries are explicit.** Native addons are unsandboxed and
    trusted; guest addons are deny-by-default under the manifest
    capabilities/limits enforced by their installed runtime layer; guest
    artifacts are recognized only when an installed layer manifest declares a
    matching `guest_runtime` provider; remote installs validate names/URLs,
    use isolated temporary directories and atomic writes; network and
    subprocess calls are bounded with process-tree timeouts.

12. **Features are additive.** `update` is an optional Cargo feature enabled
    by default (`default = ["update"]`); guest runtimes (WebAssembly, etc.)
    are installed on demand as external layers and must not return to the
    core. Keep `cargo check --no-default-features` working for new optional
    code.

13. **Tests travel with the code.** Unit tests stay beside the module;
    user-visible contracts get CLI integration tests in `tests/`; guest and
    layer integration tests live with the runtime layer repository. Refactors
    keep the full gate green.

Known debt, candidates, and boundary details are tracked in
[05 Candidates and boundaries](05-candidates-and-boundaries.md).

## Target Structure Model

This model is the structure definition to follow from today onward. Every new
module, every refactor, and every cleanup is developed with these rules.
Convergence is progressive: apply the model when touching an area; do not
create empty folders or do a big-bang rewrite.

### Recursive split by responsibility

- A folder owns one responsibility; a nested folder owns one subresponsibility
  with a concrete name.
- When a file has more than 100 lines of logic or mixes workflows, it is
  replaced by a folder with its same name: `source/plan.rs` becomes
  `source/plan/mod.rs` plus files split by responsibility.
- Inside that new folder, `mod.rs` is only a facade: declare submodules and
  re-export the narrow surface. No business logic.
- If one of the new files grows over 100 lines, split it the same way inside
  its own folder; recursion can continue at any depth as needed.
- Subfolders are created only when there is real content to split; no empty
  levels or speculative nesting.
- Exceptions above 100 lines are only for structural boilerplate (large
  imports, derive/Clap tables, embedded/generated data) and must be justified
  and recorded in this chapter; logic-heavy files must be split.

Current example of the shape (`src/cli/tui/app/keys/`):

```text
src/cli/tui/app/keys/
├── mod.rs          facade: handle_key dispatch + paste/filter entry
├── confirm.rs      unsaved-changes confirmation and quit flow
├── describe.rs     command/layer describe
├── dispatch/
├── editor/
├── filter/
├── modules/
├── navigation/
└── toggle/
```

### Tests siblings

Unit tests live beside the module in a sibling `tests.rs` or `tests/` folder,
never in a separate crate-level test tree. A module that becomes a folder
keeps its tests in the same folder (`tests.rs` or `tests/`). Crate-level
integration tests under `tests/` cover user-visible contracts; see
[02 Code layout](02-code-layout.md#test-layout).

### No Markdown in `src/`

Source files carry code comments and doc comments only (L0 notes that explain
invariants and why). Design, usage, and maintenance documentation lives under
`docs/`; do not add Markdown files inside `src/`.

### Platform folders

`src/info/platform/` follows the same recursive model per OS. Each platform
keeps a thin `mod.rs` facade and one folder per probe domain (`battery/`,
`datetime/`, `gpu/`, `live/`, `network/`, `packages/`, `software/`,
`version/`, `xpm/`, ...) with concrete files such as `probe.rs`, `parse.rs`,
`render.rs` and `tests.rs` only when that responsibility exists. Shared
helpers stay under `platform/shared/` grouped by concern (`gpu/`,
`packages/`, `commands.rs`, `constants.rs`), and WSL lives under
`platform/wsl/`. A probe file over 100 lines becomes a nested folder inside
that probe with the same recursive rule.

Current example (`src/info/platform/linux/xpm/`):

```text
src/info/platform/linux/xpm/
├── mod.rs
├── probe.rs
├── scan.rs
├── parallel.rs
├── parse.rs
├── state.rs
├── counts.rs
└── tests/
    ├── mod.rs
    ├── probe.rs
    ├── parallel.rs
    ├── state.rs
    └── fixture.rs
```

### Documentation layout (target)

Documentation mirrors the layer repositories and converges progressively:

```text
docs/
├── README.md                 bilingual documentation index
├── en/
│   ├── structure.md          English structure map
│   ├── structure/
│   │   ├── 01-architecture.md
│   │   ├── 02-code-layout.md
│   │   ├── 03-build-and-release.md
│   │   ├── 04-development.md
│   │   └── 05-candidates-and-boundaries.md
│   └── guides/               user and author guides (16 files)
└── es/
    ├── estructura.md         Spanish structure map (mirror)
    ├── structure/            Spanish chapters (mirror, same filenames)
    └── guides/               Spanish guides (mirror)
```

- `docs/README.md` indexes both languages.
- English pages are the authoring source; Spanish pages mirror them under
  `es/` with the same chapter and guide filenames.
- Structure chapters hold the model, current layout, build and release
  pipeline, development workflow, and pending cleanup. Guides hold
  task-oriented user and author documentation.
- One fact, one home: structure chapters link to guides for flags, config
  keys, and task steps; guides link to each other by relative filename; no
  Markdown lives under `src/`.
- Generated tables such as dependency attributions are regenerated from their
  source, not hand-edited.
- Ownership and freshness triggers for each document group are in
  [04 Development](04-development.md#tests-and-documentation-rules).

## Startup and Data Flow

1. `main` parses the CLI (`cli::args`) and calls `cli::dispatch::run` through
   `error::exit_on_error`. `--share` and `--tui` are validated and handled
   before general dispatch; `settings::init` configures runtime flags. Early
   flags (`--backup`, `--restore`, `--list-layouts`, `--list-modules`,
   `--clean-cache`) and maintenance flags (`--daemon-stop`,
   `--daemon-live-stop`, `--gen-config`) run before subcommands; no subcommand
   falls through to the default fetch.
2. Normal fetch loads config: defaults -> config file -> theme -> config
   providers -> CLI overrides -> layer `pre_fetch` hooks.
3. `Info::with_config` runs only probes needed by configured modules; sinf
   containers, packages, IP, plugins and extended probes run concurrently
   where independent, with the bounded cache for packages and public IP.
4. `ui` builds render nodes from `Info + Config`, renders layouts/logo, runs
   `post_render` hooks and effects/animations when enabled, and prints.
5. Addon commands resolve catalogs, prefer prebuilt artifacts, fall back to
   source or guest-runtime plans, and write artifacts and receipts atomically.
   Guest artifacts are accepted and executed only through a runtime provider
   declared by an installed layer; without one, the command fails with an
   actionable install error. Native addons do not need a layer.
6. `xfetch --tui` loads the raw config, previews theme and draft changes with
   side effects disabled, and saves precise JSONC updates atomically. TUI
   state and preview policy are described in
   [02 Code layout](02-code-layout.md#tui-architecture).
7. An unknown top-level command is resolved as an installed layer
   (`xfetch <layer> [args...]`); built-in subcommands always win, and arguments
   after the layer name are passed to the layer (`src/cli/layer_cmd.rs`).

## Security boundaries

- **Core validation and install safety.** Core validates addon names, paths,
  and URLs; installs use isolated temporary directories and atomic writes;
  prebuilt and downloaded artifacts verify SHA-256 where required; receipts
  record installed artifacts; network and subprocess calls are bounded and
  timeouts kill the process tree.
- **Native addons and layers.** Native addons and installed layers run
  unsandboxed with user privileges. Treat them as trusted code.
- **Guest addons.** Guest artifacts are deny-by-default under manifest
  capabilities and limits enforced by their installed runtime layer. The core
  does not interpret guest internals: it delegates through the generic
  `xfetch-runtime/1` provider protocol and accepts a guest artifact only when
  an installed layer manifest declares a matching `guest_runtime` provider.
- **Layer hooks.** `pre_fetch` and `post_render` hooks are opt-in. Hook
  payloads are validated; a failing hook is reported and skipped; the core
  keeps the user's `layers`, `--no-color`, `--offline`, and `--no-cache`
  settings authoritative.
- **No bundled engine.** The core bundles no guest engine. Installing a
  runtime layer is explicit (`xfetch install wasm` or
  `xfetch layer install <name>`).

See [../guides/LAYERS.md](../guides/LAYERS.md) and
[../guides/WASM.md](../guides/WASM.md) for user-facing behavior. The layer
trust boundary and provider protocol details are in `xfetch-layers/wasm`
(`SECURITY.md`, `README.md`, `docs/WASM.md`); core/layer ownership is detailed
in [05 Candidates and boundaries](05-candidates-and-boundaries.md#boundaries-core-and-optional-guest-runtime-layers).

## Related documents

- [../guides/CLI.md](../guides/CLI.md)
- [../guides/CONFIGURATION.md](../guides/CONFIGURATION.md)
- [../guides/PLUGINS.md](../guides/PLUGINS.md),
  [../guides/EFFECTS.md](../guides/EFFECTS.md),
  [../guides/EXTENSIONS.md](../guides/EXTENSIONS.md),
  [../guides/LAYERS.md](../guides/LAYERS.md),
  [../guides/WASM.md](../guides/WASM.md) (runtime layer pointer)
- [02 Code layout](02-code-layout.md)
- [05 Candidates and boundaries](05-candidates-and-boundaries.md)
