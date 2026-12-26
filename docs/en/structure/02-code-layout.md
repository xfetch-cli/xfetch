# 02 Code layout

This chapter maps the current core source tree, the TUI structure, the
platform folder pattern, the test layout, and the documentation tree. The tree
converges to the [Target Structure Model](01-architecture.md#target-structure-model);
new code follows the model even where an existing area has not converged yet.

The crate is binary-only: `src/main.rs` declares the modules and there is no
`src/lib.rs` (see [05 Candidates and boundaries](05-candidates-and-boundaries.md)).

## Core module map

```text
src/
├── main.rs                  thin entrypoint: parse CLI, call cli::run, exit_on_error
├── error.rs                 XFetchError, stable exit codes (0-7), exit_on_error
├── runtime/                 process-wide flags (flags.rs, OnceLock), logging, warnings, output capture
├── cli/
│   ├── mod.rs               Context + module wiring
│   ├── dispatch/            run, early, maintenance, commands, operations, packages, catalog, addon_family
│   ├── args/                clap derive definitions: root/{cli,enums,commands/*}, config, addons, misc, parse/
│   ├── addon_cmd/           unified addon install/update/manage handlers (install/, manage/, source.rs, update.rs)
│   ├── backup_cmd/, backup_restore/   config backup/restore, bundles, prune
│   ├── config_cmd/          config get/set/unset/validate/print/edit/reset/backup/prune (text/, value/)
│   ├── doctor/              diagnostics: checks/{addons,cache,environment,network,terminal}, platform/, report/
│   ├── fetch/               default fetch command and output modes (config.rs, run.rs, template.rs)
│   ├── template/            template parser/renderer (parser/, scope.rs, ...)
│   ├── theme_cmd/           theme commands (commands/) + remote registry client (registry/)
│   ├── tui/                 interactive configuration editor (see below)
│   ├── jsonc_edit/          comment-preserving JSONC parser/insert/replace/path
│   ├── output/              JSON and text output helpers, JSON_SCHEMA_VERSION = 1
│   ├── share/               --share filtering and plain report
│   ├── modules/             module catalog entries and listing command
│   ├── schema_cmd/          JSON Schema output (fetch, addon, backup, config, doctor, run, update)
│   ├── overrides/           runtime override validation/build
│   ├── env_cmd/, paths_cmd.rs, build_info_cmd.rs, completions.rs, settings.rs
│   ├── layer_cmd.rs         installed-layer external subcommand (xfetch <layer> ...)
│   ├── run_cmd.rs           xfetch run <command> ...
│   ├── logo_cmd.rs          logo catalog list/preview
│   ├── uninstall_cmd/       self-uninstall (prompt, remove, run)
│   └── update_cmd/          update command surface (run, rollback, report, unavailable)
├── config/
│   ├── mod.rs               facade + path helpers
│   ├── model/               Config, ModuleConfig, addon/layer/plugin/effect/provider structs, overrides, defaults
│   ├── load/                JSONC parse, merge, theme, providers, paths, modes, cache
│   ├── generate.rs          starter config generation
│   └── tests/               fields, glyphs, jsonc, layers, overrides, timeouts, support
├── info/
│   ├── mod.rs, types/       Info model (model, keys, units)
│   ├── collect/             probe pipeline, probes, plugins, snapshot, cache, bench, build, branches, cpu_extras, peripherals/
│   ├── hardware/            cpu, disk, memory, usage
│   ├── software.rs          shell/terminal/desktop/user (platform dispatch)
│   ├── system/              info (os/kernel/uptime/host), network, public_ip, wifi
│   ├── extra/               extended sinf probes: cpu/, cgroup/, network/, power/, inventory/, disk, virtualization, sensors
│   ├── format/              fields/ (base, cpu, memory, os, time), value/ (subst, render)
│   └── platform/            linux/, macos/, windows/, shared/, wsl/ + policy.rs, identity.rs
├── ui/
│   ├── mod.rs               UI facade and re-exports
│   ├── draw/                fetch render pipeline (run, output, effects, animation, unsupported)
│   ├── nodes/               Info + Config -> RenderNode tree (tree, value, palette, plugin)
│   ├── layout.rs            built-in layout dispatch
│   ├── renders/             classic/{render,compact,minimal,variants}, layouts/{section,section_box,side_block,tree}, colors, format
│   ├── custom_x/            custom-x template engine and renderer (template.rs, render/)
│   ├── logo/                ASCII/image loading (source/), style, print, frames
│   ├── image/               kitty graphics path (kitty/) and transfer helpers (transfer/)
│   ├── print/               terminal writer, frames/ (animation, effects), output/ (right, stacked, standard), daemon/
│   ├── frames.rs, pidfile.rs, terminal/, x.rs   animation frame files, PID identity files, platform terminal size, path expansion/default ASCII
│   ├── public/              public entrypoints: content, logo, render_plain
│   ├── daemon/              Unix animated-logo daemon runtime (cfg(unix))
│   ├── live/                Unix live stats daemon (state/, loop/) (cfg(unix))
│   └── win_daemon/          Windows daemon runtime (console/, live/, render/) (cfg(windows))
├── addons/                  shared addon infrastructure
│   ├── model/               AddonKind, AddonEntry, snippets
│   ├── catalog/             remote index search/available + layer routing (document, entry, layer, query, render, source)
│   ├── prebuilt/            xfetch-artifacts.json / artifact_url resolution, per-target index, native/prebuilt install
│   ├── install/             direct guest/URL installs, manifest handling, name inference
│   ├── receipt/             .install.json receipts (model, record, store, info)
│   ├── report/              install/list/info summaries and guidance
│   ├── runtime/             generic external guest-runtime seam (no Wasm code)
│   │   ├── provider/        installed layer-manifest discovery + guest_runtime matching (manifest, registry, hex)
│   │   ├── protocol/        xfetch-runtime/1 JSON envelope invocation (codec, invoke/)
│   │   └── operations/      detect, describe, execute, name, install/{download,file,source}, prebuilt/{external,install,resolve}
│   └── update/              update/check/rollback/install_all + receipt helpers
├── plugins/                 family: discovery, naming, paths, install/, manage.rs, run.rs
├── effects/                 family: constants, discovery, naming, paths, install/, manage.rs, run.rs
├── extensions/              family: discovery, naming, install/, manage.rs, runner/, types.rs
├── commands/                family: install/, manage/, run/
├── layers/                  family: install/, manage/, hooks/, runner/
├── update/                  self-updater (cfg(feature = "update"))
│   ├── flow/                options, run, rollback, confirm, command, api
│   ├── github/              release/assets/types + client/
│   ├── install/             dispatch, unix.rs + unix/, windows/ (archive, replace), update.rs
│   ├── platform/            unix.rs, unsupported.rs, windows/
│   ├── provenance/          install detection (cargo, unix, windows/)
│   ├── receipt/, signature/ (cosign, temp, verify), cargo.rs, prebuilt.rs, version.rs
├── themes/                  theme list/set/remove/export/policy
├── logos/                   logo catalog fetch/validation/model/distro
├── cache/                   JSON disk cache (packages, public IP): store, entries, lock, paths, time
├── atomic_fs.rs + atomic_fs/tests/   atomic file replacement
├── hash.rs + hash/tests/             SHA-256 helpers
├── net.rs + net/tests/               HTTP client helpers
├── subprocess/              bounded process execution (run, timeout, tree, pipe, precheck, inner)
├── install_support/         install source dirs, git, naming, validation
└── templates/               embedded config template (config.jsonc)
```

## TUI architecture

The TUI lives in `src/cli/tui/`. It keeps state, event handling, drafts and a
policy-controlled preview in short files grouped by interaction area:

```text
src/cli/tui/
├── mod.rs                 CLI surface (--tui/--config validation) + run
├── app/
│   ├── mod.rs             App state, run/event loop
│   ├── model.rs           App data model
│   ├── lifecycle.rs       startup and teardown
│   ├── save.rs            save orchestration hooks
│   ├── render/            screen, title, help overlay
│   ├── state/             construct, load, context, cursors, theme
│   ├── keys/              dispatch/, confirm.rs, describe.rs, editor/, filter/, modules/, navigation/, toggle/
│   └── menu/              state, rows, palette, palette_view, labels + addons/, filter/, text/
├── fields/                mod.rs, enums.rs, targets/, editor/, draft/, tests/
├── addons/                mod.rs, plugins/, effects/, extensions.rs, layers/, values/, tests/
├── modules/               mod.rs, plan.rs, row.rs, keys.rs, edit/, tree/, tests/
├── preview/               mod.rs, cache.rs, render.rs, logo_lines.rs, policy.rs, signature.rs, compose/, tests/
├── save/                  mod.rs, apply.rs, edit.rs, insert.rs, segments.rs, values.rs, tests/
├── style/                 mod.rs, field.rs, merge.rs, state.rs, tests.rs
├── logo/                  mod.rs, load.rs, raster.rs, style.rs, tests/
├── draw/                  mod.rs, fit.rs, frame.rs, layout.rs, screen.rs, tests.rs
└── platform/              mod.rs, unix.rs, windows.rs, other.rs
```

TUI rules:

- `App` is the single mutable state; key handlers mutate state or call
  explicit service boundaries.
- `PreviewCache` owns the probe/disk-cache boundary. Its policy disables
  effects, config providers, animations, daemons and layer hooks; only
  `preview_addons` may run info plugins.
- Drafts (`ConfigDraft`, `AddonState`, `ModuleStyleState`, `ModulePlan`) avoid
  writing untouched values; save emits changed fields and refreshes `base`.
- Terminal specifics stay in `platform/`.
- `--tui` requires an interactive terminal and accepts only `--tui` plus
  `--config`/`-c`.

## Platform folders

`src/info/platform/mod.rs` exposes the platform dispatch, and each platform
below it has a thin `mod.rs` facade. Each platform folder owns one subfolder
per probe domain, and each probe keeps a thin `mod.rs` with sibling files for
the responsibilities it actually has
(`probe.rs`, `parse.rs`, `render.rs`, `tests.rs`). Shared helpers live under
`src/info/platform/shared/` (`commands.rs`, `constants.rs`, `gpu/`,
`packages/`); WSL lives under `src/info/platform/wsl/`.

Current platform domains:

```text
src/info/platform/
├── mod.rs, policy.rs, identity.rs
├── linux/     battery/, datetime/, gpu/, live/, network/, os_release/, packages/, xpm/
├── macos/     battery/, datetime/, gpu/, live/, network/, packages/, software/, version/
├── windows/   battery/, cpu/, datetime/, gpu/, live/, network/, packages/, process/, shell/, software/, version/
├── shared/    commands.rs, constants.rs, gpu/, packages/
└── wsl/       detect.rs, mod.rs, model.rs, render.rs, tests.rs
```

Example of the `<os>/<probe>/mod.rs` pattern
(`src/info/platform/linux/xpm/`):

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

If a probe file over 100 lines or mixes workflows, it becomes a same-named
folder inside the probe and the recursive rule applies. Other platform edges
follow the same boundary rule: `ui/daemon/` and `ui/live/` are `cfg(unix)`,
`ui/win_daemon/` is `cfg(windows)`, and terminal or OS specifics stay in
`ui/pidfile.rs`, `ui/terminal/`, `addons/install/platform/`, `cli/tui/platform/`, `update/platform/`,
`update/provenance/`, and `subprocess/`.

## Test layout

- **Unit tests live beside the module** in `tests.rs` or a `tests/` folder:
  for example `config/tests/`, `addons/runtime/tests/`, `ui/renders/tests/`,
  `info/platform/linux/xpm/tests/`. Fixtures live next to those tests.
- **Crate integration tests live in `tests/`** at the repository root:
  - `tests/cli.rs` drives the built binary with isolated `HOME`/`XDG` dirs
    and checks JSON/text output, exit codes, config, theme, backup, addon,
    layer, and run flows.
  - `tests/share_mode.rs` covers the `--share` filtering and plain report
    contract.
  - `tests/help_snapshots.rs` compares help, list, modules and schema output
    with `tests/snapshots/*.txt`, and enforces ASCII-only help output with no
    emojis.
- **Manual end-to-end check:** `scripts/test-cli-sandbox.sh [xfetch-binary]`
  runs a release-binary checklist in a temporary sandbox. It is not part of
  `cargo test`; see [05 Candidates and boundaries](05-candidates-and-boundaries.md)
  for its pending Wasm-layer updates.
- Guest and layer integration tests live with the runtime layer repository
  (`xfetch-layers/wasm/tests/`), not in the core `tests/` directory.

## Documentation layout

The English tree currently matches the target defined in
[01 Architecture](01-architecture.md#documentation-layout-target):

```text
docs/
├── README.md                 bilingual documentation index
├── en/
│   ├── structure.md          English structure map
│   ├── structure/            this chapter set (01-architecture .. 05-candidates-and-boundaries)
│   └── guides/               user and author guides (16 files)
└── es/
    ├── estructura.md         Spanish structure map (mirror)
    ├── structure/            Spanish chapters (mirror; same filenames)
    └── guides/               Spanish guides (mirror)
```

- Structure chapters are maintainer documentation: architecture rules, current
  layout, build/release, development workflow and pending cleanup.
- Guides are task documentation: installation, configuration, CLI, addons,
  runtime layers and references. Guides link to each other by relative filename
  within `guides/`; structure chapters link to guides as `../guides/<FILE>.md`.
- `docs/README.md` is the only index; it links both languages.
- Editing and freshness rules are in
  [04 Development](04-development.md#tests-and-documentation-rules).
