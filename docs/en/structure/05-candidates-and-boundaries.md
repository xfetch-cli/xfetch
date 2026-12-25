# 05 Candidates and boundaries

This chapter records what is still off the
[Target Structure Model](01-architecture.md#target-structure-model),
candidate structure cleanups, the boundaries between the core and optional
guest runtime layers, the boundaries between addon families, and the
prioritized risks. Candidates are proposals, not existing paths; evaluate each
against the model before creating modules.

## Known debt to pay down

1. **`src/themes/active.rs` calls `crate::cli::jsonc_edit`.** It uses
   `Segment` and `replace_value_preserving` to rewrite the `theme` key. JSONC
   editing belongs in shared infrastructure, not under `cli`.

2. **`config` depends on `ui`.** `src/config/model/config.rs` imports
   `crate::ui::custom_x::CustomX`, and `src/config/generate.rs` calls
   `crate::ui::is_known_layout`. Configuration must not depend on
   presentation; the layout registry and custom-x data type belong in a
   neutral module.

3. **`src/ui/nodes/tree.rs` imports `crate::info::format`.** It uses
   `format_gpu_list`, `format_packages`, and `format_value`. Formatting should
   move to presentation or a shared value-format module.

4. **`src/ui/` mixes drawing with daemon and live runtime loops.** The daemon
   orchestration lives in `ui/daemon/`, `ui/live/`, `ui/win_daemon/`, and
   `ui/pidfile.rs` alongside rendering. Runtime orchestration should be
   separated from pure rendering.

5. **`src/runtime/flags.rs` stores process-wide flags in a `OnceLock`.** It is
   a pragmatic global used by log, offline, and no-color helpers across
   layers. New code should prefer explicit context where practical.

6. **The crate is binary-only.** `src/main.rs` declares the modules and there
   is no `src/lib.rs`. A narrow library surface would enable integration tests
   and stricter visibility boundaries.

7. **Family installers repeat parts of the source/prebuilt/guest flow.**
   `plugins/install/`, `effects/install/`, and `extensions/install/` carry
   parallel `artifact.rs`, `build.rs`, `cargo.rs`, `direct.rs`, `remote.rs`,
   and `source.rs` files with the same responsibilities;
   `commands/install/` and `layers/install/` have already diverged. Share more
   through `src/addons/install/` and `src/addons/prebuilt/`.

8. **JSONC array editing edge cases.** `src/cli/jsonc_edit/` preserves
   comments, but reorder/append edge cases and unusual nested fallbacks can
   drop formatting or reassign comments. Keep new editors aware of those
   limits and add tests before widening usage.

9. **Stale post-Wasm-split tooling.**
   - `scripts/test-cli-sandbox.sh` still expects `build-info` to print
     `wasm support` and exercises `xfetch wasm wit|inspect|run` without
     installing the wasm layer. `build-info` prints `guest runtime:
     layer-provided`, and the `wasm` command comes from the installed layer.
   - `install.sh` keeps the Android-era `--no-default-features --features
     update` branch and the `XFETCH_ANDROID_WASM` flag described as building
     wasm support. The core has no wasm feature and `default = ["update"]`, so
     both paths currently select the same feature set.

## Resolved or moved since the previous architecture revision

- The Wasm engine, WIT, static `wasm` subcommand, `wasm` Cargo feature, and
  `wasmtime`/Cranelift dependencies were removed from the core. Guest runtime
  execution now goes through the generic `src/addons/runtime/` seam, and the
  layer lives in `xfetch-layers/wasm`.
- The 100-line target is met: all 1223 `.rs` files are at or under 100 lines,
  and no exception is recorded.
- Large monoliths were split into folders with thin facades: `runtime.rs` is
  now `runtime/`, `ui/daemon.rs` is now `ui/daemon/`, `ui/nodes.rs` is
  `ui/nodes/`, `cli/jsonc_edit.rs` is `cli/jsonc_edit/`, and addon family code
  is split into `install/`, `manage/`, and `run/` or `runner/` folders.

## Candidate structure cleanup

These are candidate directions, ordered by structural impact. Each should
land as its own refactor with no behavior change.

1. **Narrow `lib.rs` surface.** Expose only the error type, config/info
   models, and selected contracts from `src/lib.rs`; keep `main.rs` as a thin
   binary. This unlocks external integration tests and visibility enforcement.
2. **Explicit runtime context.** Replace `runtime::flags` `OnceLock` reads
   with a `RuntimeContext` threaded through dispatch and services; keep the
   logging helpers thin wrappers over the explicit context.
3. **Shared JSONC infrastructure.** Move `jsonc_edit` out of `cli` into a
   top-level shared module (proposed `src/jsonc/`) used by config, themes, the
   TUI, and backup tooling.
4. **Value formatting boundary.** Introduce a shared value-format module (or
   move the formatting into `ui`) so `ui::nodes` no longer imports
   `info::format`.
5. **Layout and custom-x ownership.** Move the `CustomX` data type and the
   known-layout list/registry out of `ui` so `config` holds plain data and
   `ui` interprets it, removing the `config -> ui` edge.
6. **Daemon runtime extraction.** Move `ui/daemon/`, `ui/live/`,
   `ui/win_daemon/`, and `ui/pidfile.rs` orchestration into a runtime/service
   module outside `ui` (proposed `src/daemon/` or similar); keep `ui` as
   rendering only.
7. **Shared addon install plans.** Define family-neutral install plans in
   `addons/install/` and `addons/prebuilt/`; families keep naming, discovery,
   paths, and family defaults. Start with the parallel
   `artifact`/`build`/`cargo`/`direct`/`remote`/`source` files in plugins,
   effects, and extensions.
8. **JSONC array editing hardening.** Add focused tests and tighten reorder,
   append, and nested fallback behavior in `src/cli/jsonc_edit/` before more
   callers depend on it.
9. **Tooling alignment.** Fix the attributions output path, update the
   sandbox script for the layer-provided `wasm` command, and remove or relabel
   the Android wasm flags in `install.sh`.

## Boundaries: core and optional guest runtime layers

| Core owns | Layer owns |
| --- | --- |
| CLI dispatch, config, info probes, rendering, addon catalog/prebuilt/receipt/report/update infrastructure | Runtime engine, guest policy and limits, manifest interpretation, artifact inspection, WIT/contracts for guests, runtime tooling commands |
| Generic external runtime seam `src/addons/runtime/` (provider discovery, `xfetch-runtime/1` protocol, operations) | Provider binary that answers `xfetch-runtime/1` operations over stdin/stdout |
| Layer install/update/remove/hooks/runner (`src/layers/`) and external subcommand dispatch (`src/cli/layer_cmd.rs`) | Top-level commands exposed as `xfetch <layer> ...`, plus its own `xfetch-layer.json`, `index.json`, `xfetch-artifacts.json`, CI, releases, and docs |
| Compatibility with historical `.wasm` artifact names and receipts | Concrete guest formats, magic bytes, manifests, and prebuilt artifacts |

Contract and current example:

- A layer manifest declares a `guest_runtime` block with `id`, `protocol`
  (`1`), `extensions`, and `magic_hex`. `xfetch-layers/wasm/xfetch-layer.json`
  declares `id: "wasm"`, `protocol: 1`, `extensions: ["wasm"]`, and
  `magic_hex: "0061736d"`.
- Core discovery (`src/addons/runtime/provider/`: `manifest.rs`, `registry.rs`,
  `hex.rs`) reads installed layer manifests, matches `guest_runtime` blocks,
  and ignores malformed or incompatible blocks.
- The provider envelope is JSON over stdin/stdout: a request with
  `protocol: "xfetch-runtime/1"`, `operation`, and `args`; a response with
  `protocol`, `ok`, and `result` or `error`. Operations: `detect`, `describe`,
  `execute`, `install_file`, `download_install`, `install_source`,
  `name_from_path`, `prebuilt_resolve`, `prebuilt_install`.
- `xfetch-layers/wasm` is the reference layer: layer `wasm`, native binary
  `xfetch-layer-wasm`, publishable library crate `xfetch-layer-wasm` (library
  name `xfetch_wasm_runtime`), tools `xfetch wasm inspect|run|wit`, vendored
  WIT in `wit/xfetch-runtime.wit`, and its own docs (`README.md`,
  `docs/WASM.md`, `SECURITY.md`). Its `xfetch-artifacts.json` starts with an
  empty `artifacts` map until a tagged release populates per-target hashes, so
  installers fall back to building from source until then.

Rules:

- Do not add a concrete runtime name, format, engine dependency, or Cargo
  feature to the core. The core seam stays generic.
- A change to the manifest block or JSON envelope bumps the protocol version
  and updates both sides plus their protocol tests.
- Guest artifacts and historical `.wasm` naming/receipts stay compatible with
  the provider installed; the core does not delete installed addons when a
  layer is missing.
- Without the layer, native addons keep working. Guest artifact install and
  execution fail with an actionable error that names the install command
  (`xfetch install wasm` / `xfetch layer install <name>`).
- Core release artifacts do not bundle any layer; each layer repository owns
  its build, target matrix, signing, catalog entry, and documentation.
- User-facing behavior for layers and the Wasm runtime is documented in
  [../guides/LAYERS.md](../guides/LAYERS.md) and
  [../guides/WASM.md](../guides/WASM.md); the layer authoring docs live in the
  layer repository.

## Boundaries between addon families

| Family | Purpose | Entry / config | Code |
| --- | --- | --- | --- |
| Plugins | Add information lines or animate the logo | `plugins` config; `info_provider` and `logo_animation` guests | `src/plugins/` |
| Effects | Transform rendered output | `effects` config; intro effect | `src/effects/` |
| Extensions | Mutate configuration at load time | `config_providers`; extension request/response | `src/extensions/` |
| Commands | CLI command addons | `xfetch run <name> ...` | `src/commands/` |
| Layers | Complete features with top-level commands and optional hooks | `xfetch <name> ...`; `layers` config with `pre_fetch`/`post_render` | `src/layers/` |

Shared infrastructure (`src/addons/`) owns:

- the addon model (`model/`: kinds, entries, snippets),
- catalog search/routing (`catalog/`),
- prebuilt resolution and installation (`prebuilt/`),
- direct install and manifest helpers (`install/`),
- receipts (`.install.json`) and reports (`receipt/`, `report/`),
- update, check, rollback, and install-all flows (`update/`),
- the generic guest runtime seam (`runtime/`).

`src/install_support/` owns source checkout, directories, naming, and
validation; `net/`, `subprocess/`, `atomic_fs/`, `hash/`, and `cache/` are
shared infrastructure.

Rules:

- Families own their constants, naming, discovery, paths, install specifics,
  management, and run/runner code; they do not depend on `cli` or `ui`.
- Shared `addons/` code does not depend on any family.
- Do not duplicate lifecycle logic (catalog, prebuilt, receipts, report,
  update) in a family; add it to `addons/` and call it.
- Guest execution always goes through `addons/runtime/`; families never branch
  on a concrete guest runtime.
- Layer hooks are validated and run in config order; a failing hook is
  reported and skipped and never aborts the fetch.

## Prioritized risks

1. **Core/layer contract drift.** The provider manifest block and
   `xfetch-runtime/1` protocol are implemented in two repositories with
   separate test suites. A one-sided change breaks guest installs or
   execution. Mitigation: version the protocol, keep protocol tests in
   `src/addons/runtime/tests/` and end-to-end tests in the layer, and update
   both sides in the same change.
2. **Structure and documentation drift.** The module map, build/release
   description, and debt list go stale as folders move; CI has no docs build,
   link check, or drift check. Mitigation: update the owning structure chapter
   in the same change as the code, treat the `02 Code layout` map as part of
   any module move, and add a link/doc check if the docs set grows.
3. **Stale post-split tooling.** `install.sh` Android flags, the sandbox
   script's Wasm expectations, and the attributions output path can mislead
   builds and maintenance. Mitigation: align the three scripts with the layer
   model and the docs tree before relying on them in a release or CI gate.

## Related documents

- [01 Architecture](01-architecture.md)
- [02 Code layout](02-code-layout.md)
- [../guides/LAYERS.md](../guides/LAYERS.md)
- [../guides/WASM.md](../guides/WASM.md)
