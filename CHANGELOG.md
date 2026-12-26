# Changelog

## 2026-12-26 v1.0.8

### Added

- Extended core modules backed by sinf 0.1.3:
  - CPU: `cpu:vendor`, `cpu:microcode`, `cpu:topology`, `cpu:caches`.
  - System: `virtualization` (hypervisor/container) and `cgroup` (v1/v2
    limits, usage, PID/IO controllers and PSI).
  - Disks: `disk:partitions` and `disk:devices`.
  - Network: `interfaces:link` (state, speed, duplex, carrier and counters)
    and `neighbors` (ARP/NDP table, multicast entries filtered).
  - Hardware inventory: `power_supplies`, `sensors`, `firmware`,
    `memory:hardware`, `pci` and `displays`.
  The probes are opt-in and only run when a module is listed in `modules`;
  multi-entry values are bounded, display text is sanitized, and serial
  numbers are omitted. They are available to normal rendering, `--get`,
  templates, `--json` (optional keys), daemon policies and the TUI. `--share`
  hides `neighbors` and `interfaces:link` by default.
- Layer installs and updates now prefer prebuilt native artifacts too:
  `xfetch-artifacts.json` (root path supported), raw release binaries, SHA-256
  verification, `--prebuilt` to require an artifact and `--source` to compile
  from source. `layer update` and `install --all` follow the same policy.
- TUI: list filters (`/`), command palette (`:`/`Ctrl-P`), full help overlay
  (`?`), unsaved-change confirmation, layer hook/args/timeout editing,
  `plugin:<name>` module rows, new config fields (`header_icons`,
  `logo_kitty`, `logo_color(s)`, daemon/live options, animation `frames_path`),
  cursor-aware editor with undo/redo and bracketed paste, real logo preview
  (configured ASCII/image, animation frames, default art, missing-file
  placeholder) and preview/logo caching improvements.

- Benchmark guides `docs/en/guides/BENCHMARKS.md` and
  `docs/es/guides/BENCHMARKS.md` with macOS workloads vs fastfetch, per-probe
  latency, all fetch tools, RSS and footprint tables; linked from `docs/README.md`,
  `docs/en/structure.md` and `docs/es/estructura.md`.
- Windows benchmark section in both benchmark guides (xfetch vs fastfetch
  workloads, per-probe latency, all winget fetch tools, footprint) and the
  reproducible `scripts/bench-windows.ps1` flow that produces it.
- Linux benchmark section in both benchmark guides (xfetch vs fastfetch
  workloads, per-probe latency, installed fetch tools, footprint) and the
  reproducible `scripts/bench-linux.sh` flow that produces it; the script
  isolates `HOME`/XDG paths, uses a small C timing/RSS harness and
  auto-detects optional fetch tools on `PATH`.

### Changed

- Updated `sinf` from 0.1.1 to 0.1.3 and enabled its `hardware` feature.
  Existing probes pick up the release's fixes for PCI/network inventory,
  `/proc/diskstats`, macOS/Windows probes and SMBIOS parsing without caller
  changes.
- Dependencies now resolve from online releases: `sinf` 0.1.3 and the four
  `xfetch-*-api` 0.3.3 crates from crates.io. The local `../api` path
  dependencies, the `.cargo/config.toml` `sinf` patch, and the CI/installer API
  checkouts were removed.
- macOS probes optimized: GPU uses `sinf::gpu::Gpus` (IOKit) with a
  `system_profiler` fallback, battery uses `sinf::hardware::Hardware` (IOKit),
  datetime formats in-process with `libc::localtime_r`, and subprocess waiting
  polls adaptively from 1 ms to 5 ms instead of a fixed 20 ms sleep.
- macOS disk listing now uses sinf's opt-in fast storage flow
  (`DiskRefreshKind::with_fast_storage()`) released in sinf 0.1.3 and the
  temporary local `getfsstat` module was removed. Default JSON benchmark:
  7.49 ms vs fastfetch 44.65 ms.
- Windows fetch path optimized without changing output:
  - Shell detection walks only the process ancestors with `OpenProcess` +
    `NtQueryInformationProcess` + `QueryFullProcessImageNameW` instead of
    refreshing every sinf process on each fetch.
  - Config and cache roots read `%APPDATA%` / `%LOCALAPPDATA%` on Windows
    (falling back to `dirs` when absent), avoiding slow Known Folder lookups
    on every fresh process.
  - The sinf snapshot and the probe threads now run concurrently; the package
    probe counts Scoop apps from `$SCOOP\apps` / `$SCOOP_GLOBAL\apps` directly
    (keeping `scoop list` as fallback) in parallel with `winget list`.
  - Failed or empty package probes are no longer written to the 300 s cache.
- Windows backend optimizations in sinf 0.1.3:
  hardware inventory enumerates only the PCI/USB bus enumerators once and
  reads only the properties each loader needs; network refresh uses one
  `GetIfTable2` snapshot, reads unicast IP networks with
  `GetUnicastIpAddressTable` and MACs from those rows (avoiding the ~15 ms
  cold-start cost of `GetAdaptersAddresses`), and skips the WLAN API when no
  802.11 adapter exists; `cpu_details` skips power-scheme and frequency
  queries when the CPU list is empty. The `sinf` dependency is pinned to the
  published 0.1.3 release in `Cargo.toml` and `Cargo.lock`.
- Linux fetch path optimized without changing collected information:
  - The additive `sinf` APIs `Gpus::new_with_refreshed_names()`,
    `Networks::new_with_refreshed_addresses()` and
    `Hardware::new_with_specifics(HardwareRefreshKind)` provide the optimized
    library paths: GPU names resolve from `/sys/bus/pci/devices` + `pci.ids`
    without NVML/Vulkan (keeping xfetch's `lspci -mm` fallback),
    address-only network modules use a single `getifaddrs` pass, and
    hardware inventory loads only the requested sections. Existing sinf
    methods and Windows/macOS behavior are unchanged; xfetch calls the new
    methods from the Linux probe edge.
  - xpm and pacman package database scans run on bounded scoped worker threads
    for large databases, and `pacman -Qn`/`-Qm` are skipped when pacman's local
    database is empty.
  - Extended CPU/inventory branches are collected concurrently on Linux, and
    the UI render paths query terminal width through a platform-split helper
    (`ui/terminal/linux.rs` ioctl; `ui/terminal/other.rs` keeps crossterm on
    other platforms) instead of crossterm's `tput` subprocess fallback in
    pipes and redirects.
  - On Linux, CLI parsing skips help-only clap customization unless help is
    requested and handles `--version`/`-V` directly, reducing startup and
    `--help` latency; other platforms keep the previous parser path.
  - Layer-name platform rules moved to `addons/install/platform/`
    (Windows keeps its previous URL behavior; Linux strips host target
    suffixes for local paths and URLs), and UI terminal sizing moved to
    `ui/terminal/` so platform updates stay isolated.
- `Info` now carries extended probe values through `ExtraInfo`, and the module
  registry exposes the new keys to layouts, JSON, share and TUI.
- Extended probe formatters live under `src/info/extra/` (one file per probe
  family plus bounded inventory submodules).
- The `cli/tui` tree was modularized into focused folders/submodules (state,
  keys, menu, dialogs, fields/drafts, editor, addons, modules, preview,
  platform) with no behavior change.

### Security

- Updated `wasmtime` and `wasmtime-wasi` to 52.0.1, closing
  RUSTSEC-2026-0691, RUSTSEC-2026-0692 and RUSTSEC-2026-0693.
- Updated `viuer` to 0.15.0 (preserving the half-block fallback),
  `windows-sys` to 0.101.0, and every other direct and transitive dependency
  to its latest release. Minimum Rust version is now 1.98.0.

### Fixed

- Layer and addon handling: direct native layer file installs copy a sibling
  `xfetch-layer.json` / `<stem>.json` manifest as the layer sidecar on Windows
  and Linux, so guest runtime providers declared by the layer are discovered
  and wasm addons execute on Linux; Windows paths still use the Windows-only
  `name_from_path` / core fallback rules for separators, drive prefixes,
  `\\?\` paths and case-insensitive `.wasm` suffixes. macOS keeps its
  previous behavior.
- Layer release assets named `xfetch-layer-<name>-<target-triple>` now infer
  `<name>` on Linux for local paths and URLs (Windows keeps its existing path
  behavior), so downloaded Linux layer binaries install under the expected
  layer command name. The central
  `xfetch-layers/catalog` now routes `wasm`, so `xfetch install wasm` /
  `xfetch layer install wasm` resolve the wasm runtime layer and its prebuilt
  artifacts, and official wasm plugins, effects, extensions and commands were
  verified end-to-end on Linux (core modules and component-model guests).
- Windows builds are warning-free again: test-only imports in the Windows
  daemon and update install tests are gated, and the unused `size` import in
  the animated daemon entry was removed.
- `--share` now hides `neighbors` in addition to `interfaces` (and therefore
  `interfaces:link`).
- TUI dirty tracking, save-base refresh, theme color merging, filter index
  mapping and terminal/panic restoration were corrected; logo images and
  probes are cached and no longer re-probed on reorder/style-only edits.

### Maintenance

- Silenced Linux-only unused re-exports and isolated the TUI layer-options
  unit test from host-installed layers so `cargo clippy --all-targets -- -D
  warnings` and `cargo test` pass with local addons installed.
- Feature-gated the update CLI tests and the wasm e2e suite so
  `--no-default-features`, `wasm`-only and `update`-only test runs pass.
- Added `docs/ARCHITECTURE.md` and `context/xfetch/architecture.md` with the
  programming model, dependency rules, module map and change checklist.
- Updated `docs/CONFIGURATION.md`, `docs/CLI.md`, `docs/LAYOUTS.md` and the
  `modules_json` snapshot for the new module keys and JSON fields.

## 2026-12-10 v1.0.7

### Added

- Remote addon installs and updates now prefer published prebuilt artifacts.
  Wasm addons use `artifact_url` + `sha256` from `xfetch-<kind>.json`; native
  addons use per-target URLs and digests from `xfetch-artifacts.json`. Fresh
  machines no longer need Git or a Rust toolchain for remote installs. Native
  artifacts are published for Linux x86_64/aarch64, macOS x86_64/aarch64 and
  Windows x86_64.
- `install --all` downloads prebuilt artifacts by default; `--source` restores
  the source build and `--prebuilt` requires a published artifact.
- `install --all` keeps going after individual failures and prints a final
  list of installed, already installed and not installed addons for both
  prebuilt and source installs. JSON output adds `skipped` and `failed`.
- Addon `update` prefers prebuilt artifacts. It falls back to the recorded
  source only when no artifact is published for the platform or when
  `--source` is used, and source builds now pin the catalog `ref` (branch, tag
  or commit) instead of cloning the default branch.

### Fixed

- Updated `serde` to 1.0.230 after the 1.0.229 release was yanked.
- Addon `update` is fail-closed on prebuilt metadata or SHA-256 errors: it
  keeps the installed version, reports the error and exits non-zero instead of
  silently rebuilding from source with an unpinned revision.
- Installing or updating an addon over the other runtime now removes the stale
  artifact (native binary, or wasm plus sidecar) so the new runtime is the one
  that runs. Update backups snapshot both runtimes and `rollback` restores the
  previous one.
- Catalog-supplied install names are validated before being used in file
  paths, rejecting separators, `.`/`..` and other unsafe characters.
- `install --all` rejects `--repo` instead of silently ignoring it and
  installing from the official catalog.
- `update` exits non-zero when any addon could not be updated.
- A receipt write failure after a successful install or update is reported as
  a warning instead of a failure, and each update attempt keeps a single
  backup.
- Addon install/update progress and warnings go to stderr when `--json` is
  set, so stdout stays a single JSON document.

## 2026-12-07 — v1.0.6

### Added

- Extended core modules backed by sinf 0.1.1: `cpu:temp` and `cpu:power`
  (CPU details), `disk:health`, `disk:io` and `disk:inodes` (SMART, I/O and
  inode data for the first disk), plus `dns` and `wifi` (DNS servers and
  wireless SSID/signal/frequency). The extra probes only run when their module
  is present in `modules`; values are available to normal rendering, `--get`,
  templates and as optional `--json` keys.
- `wifi` strips control and bidirectional-override characters from
  attacker-controlled SSIDs/interface names before rendering.
- `--share` hides `dns` and `wifi` by default.
- New **layers**: complete installable features invoked directly as
  `xfetch <name> [args...]`. Layers are managed with `xfetch layer ...`
  (`addon layer ...` works too), install as native or wasm artifacts under
  `~/.config/xfetch/layers`, and return a JSON response with stdout, stderr,
  exit code and an optional layout `render` flag. Layer discovery now uses the
  central `xfetch-layers/catalog` routing catalog: routes are searched in
  order with `dev` first, and a single `xfetch layer install <name>` uses the
  matching layer repository. `--repo` bypasses routing; the default fallback
  repository is `xfetch-layers/dev`. A layer repository can keep its source
  at the repository root when `xfetch-layer.json` declares the requested
  name, so one repository can ship one installable bundle with several
  features.
- Layer fetch hooks: the `layers` config list enables `pre_fetch` (replace
  the resolved config before probes/rendering) and `post_render` (replace the
  rendered content lines before effects/printing). Hook failures are reported
  and skipped.
- The TUI lists installed layers and shows their hooks; `layer info` runs the
  layer `describe` operation.
- Added the `layer` world to the vendored WIT and wasm tooling
  (`xfetch wasm run --kind layer`).
- `xfetch layer install --help` documents the ordered source, repository,
  SHA-256, name, manifest, all and force options, plus that each installed
  layer owns its own `--help`.
- Android support integrated into `install.sh`: detects Termux and
  proot-distro, installs the matching packages (including cargo/rustc), and
  builds with `--no-default-features --features update` by default because
  wasmtime can be unstable on some arm64 devices. Set
  `XFETCH_ANDROID_WASM=1` to opt into wasm.
- Installer: X Linux (`ID=x`, `ID_LIKE=arch`) is detected as a separate
  `xlinux` distribution and uses `xpm` (`sync`, `install --needed`) for build
  dependencies and the Rust package. It is not merged into the `arch`/pacman
  path; package names remain the Arch names.

### Fixed

- The installer now detects proot-distro before native Termux. proot-distro
  binds Termux's `$PREFIX` (including `pkg`) into the guest, so the old check
  could mistake a Debian/Ubuntu proot guest for Termux and install packages
  with the wrong manager. proot guests now use their guest package manager and
  keep the Android build flags.
- `xfetch layer install .` derives the installed name from the canonical
  repository directory instead of failing on `"."`.
- Remote layer installs accept a repository root as the layer source when
  `xfetch-layer.json` declares the requested layer name.
- The installer now picks up an existing rustup cargo/rustc in
  `~/.cargo/bin` before deciding that Rust is missing.
- The installer verifies that `cargo --version` and `rustc --version` succeed
  and that both are at least 1.97. Incomplete rustup installs without a default
  toolchain are repaired instead of failing halfway through the build.
- `--yes` now authorizes system dependency installation, so a virgin system
  with only Rust/cargo can be provisioned non-interactively.
- System dependencies are installed before Rust, and the distro commands now
  include `pkg-config` and CA certificates.

### Security

- Updated `wasmtime` and `wasmtime-wasi` from 51.0.0 to 51.0.1 to address
  RUSTSEC-2026-0633 through RUSTSEC-2026-0648. `cargo audit` is clean.
- Updated `serde_json` from 1.0.154 to 1.0.157 to address RUSTSEC-2026-0649
  (RawValue deserialization skips validation) and RUSTSEC-2026-0650 (stack
  overflow when parsing untrusted `Value` input).

### Maintenance

- Bumped `sinf` from 0.1.0 to 0.1.1. No source changes were needed for the
  existing probes; the new release is used for the extended detail APIs above.
- Added `xfetch-layer-api` 0.3.3 as a path dependency; it carries the shared
  layer request/response/description types. The plugin, effect and extension
  API path dependencies are now 0.3.3 as well.
- Locked the transitive `windows` crate to 0.101.0 for `sinf` 0.1.1. The
  0.62.x API declares `TCP_ESTATS_DATA_RW_v0::EnableCollection` as `bool`,
  which breaks `sinf`'s Windows backend; 0.101.0 keeps it as `u8` and
  compiles on Windows.

## 2026-12-03 — v1.0.5

### Security

- Restore is confined to the xfetch config directory by default; absolute
  escapes, `..`, escaping symlinks, oversized bundles and oversized payloads
  are rejected. `--allow-external-paths` restores outside it explicitly.
- Theme names are validated and theme files may only set visual keys;
  non-visual config keys are rejected on install and ignored on merge.
- Remote wasm downloads require a SHA-256 digest; manifest build commands ask
  for confirmation (or `XFETCH_ALLOW_BUILD=1`); catalogs require HTTPS except
  on loopback.
- `xfetch update` verifies `SHA256SUMS.bundle` with cosign when available;
  `XFETCH_REQUIRE_SIGNATURE=1` fails closed without it.

### Reliability

- The cache now uses atomic writes, a best-effort lock and size/entry/age
  limits.
- Invalid config files warn instead of silently falling back to defaults.
- `theme set` edits JSONC structurally and writes atomically; `theme export`
  rejects unsafe names.
- Daemon PID files store the process start time and are validated on every
  stop, including macOS.
- The logo catalog uses `ureq` over HTTPS instead of spawning `curl`.

### Maintenance

- Bumped `xfetch-plugin-api`, `xfetch-effect-api`, `xfetch-command-api` and
  `xfetch-extension-api` to `0.3.2`; all four are published on crates.io.
  `xfetch-api-common` and `xfetch-guest-api` remain at `0.3.1`. Addons that
  required source changes were bumped one patch; unchanged addons keep their
  versions.
- Restore logic moved to `src/cli/backup_restore.rs`; shared wasm/lookup
  helpers live in `src/install_support.rs`.
- Split the largest core modules (config, doctor, CLI args/theme/config
  commands, wasm install/manifest/host, addons, update, backup, UI
  renderers/logo/live, info and template) into focused submodules; no
  implementation file exceeds ~300 lines.
- Moved all unit tests into sibling `tests.rs` files with one-line
  descriptions; implementation files no longer contain test code.
- CI now runs fmt and clippy on Linux/macOS, a 1.97.0 MSRV check and LLVM
  coverage. Added `rust-toolchain.toml` and `rust-version = "1.97.0"`.

### TUI

- Added `--tui`: a full-screen, JSONC-aware configuration editor with a live
  preview of the fetch. The existing config is loaded when present; saving a
  missing config creates it. Unknown fields and comments are retained by the
  token-aware editor.
- The main menu edits `layout`, `theme`, `show_keys`, `show_colors`,
  `preview_addons`, module visibility, `share_hide`, plugins, effects,
  extensions, commands, the logo and `custom_x`.
- Modules and share exclusions are navigable submenus with per-module state
  (`show`, `hidden`, `default`) and counts. Modules can be reordered with
  `J`/`K`; groups can be created, renamed, indented and dissolved. Per-module
  `labels`, `icons`, `colors` and `formats` are edited in place.
- Added Logo, CustomX and Advanced submenus for `logo_path`, `ascii`,
  `logo_width`, `logo_height`, `logo_gap`, `logo_padding`, `logo_type`,
  `logo_kitty_transfer`, every `custom_x` field, `palette_style`, `key_width`,
  `footer_text`, `os_wsl_style`, `daemon`, `daemon_live`,
  `disable_ip_fetching` and `disable_cache`.
- Plugins, effects and extensions expose activation plus their configurable
  options: `args`, `timeout_secs`, effect `style`/`duration_ms`/`fps`, logo
  animation options and extension resources. Invalid JSON or numeric values
  are rejected before the draft changes.
- Added a Commands submenu listing installed commands; `Enter`/`d` runs the
  command API `describe` operation without executing the command.
- Extensions that implement the `describe`/`apply` resource API expose their
  sub-configs under Extensions. Opening one edits an isolated JSONC context and
  `Esc` returns to the main config without touching it.
- `preview_addons` can execute installed info plugins in the preview. Config
  providers, effects, logo animations and daemons remain disabled in the
  preview and are labelled as such; they are never run implicitly.
- `s` saves the draft with the comment-preserving JSONC editor; `r` bypasses
  the on-disk Info cache.
- Added the modular `src/cli/tui/` tree and platform projections under
  `src/cli/tui/platform/`.
- Added the generic admin `describe` operation to the plugin, effect, command
  and extension APIs; Rust entrypoints answer it automatically and command
  addons use the shared command request parser.

### Share mode

- Added `--share`: prints the configured modules as plain `key: value` lines
  without the logo, module icons, colors or boxed layouts.
- Share mode hides identifying modules by default: `user`, `hostname`/`host`,
  `header`, `local_ip`, `local_ip:v6`, `public_ip`, `interfaces`, the
  `palette` row and all plugin output.
- Added `share_hide` to the config for extra module exclusions; exact keys,
  `packages` (all `packages:<manager>` keys) and `plugin` (all plugin keys)
  are supported. The built-in list is always applied.
- `--share --json` emits `{"schema_version": 1, "values": {...}}` with the
  filtered fields.
- Share mode does not run info plugins, config providers, effects or logo
  animations, and disables public-IP fetching. It accepts only `--json` and an
  optional `--config <PATH>`.
- Moved the implementation to `src/cli/share.rs` and dispatched it with the
  other CLI flags.
- Added isolated share-mode tests and updated the CLI, configuration, README
  and generated-config documentation.

### Dependencies

- Updated `url` to 2.5.9 and `wasmtime`/`wasmtime-wasi` to 51.0.0, along with
  their transitive Cranelift, WASI and parsing dependencies. This closes
  RUSTSEC-2026-0592, RUSTSEC-2026-0566 through RUSTSEC-2026-0573 and
  RUSTSEC-2026-0587. The guest ABI, WIT worlds, CLI and configuration are
  unchanged.
- Refreshed `docs/ATTRIBUTIONS.md` from the new lockfile.

### Contributors and process

- Added `CONTRIBUTORS.md` and a short contributors appendix to `LICENSE`.
- Updated `CONTRIBUTING.md`: pull requests must target the `dev` integration
  branch; `main` is release-only.

## 2026-11-16 — v1.0.4

### Layouts

- Fixed box and side-block widths for CJK and other wide characters: the
  classic box, section box and side block layouts now measure visible terminal
  width with `console::measure_text_width` instead of counting Unicode scalar
  values. This keeps right borders aligned for `banner-text` and other
  CJK/emoji values without invisible padding.

### Images

- Render PNG/JPEG logos through the native Kitty graphics protocol without
  terminal queries, with half-block fallback outside Kitty.
- Added `logo_kitty_transfer`: `inline` by default, or `file` to write pixels
  to an owner-only temporary file. `file` falls back to inline on failure.
- SVG and Sixel are not supported; image logos use PNG and JPEG.

### Dependencies

- Updated `clap_mangen` to 0.3 and `getrandom` to 0.4.

### Licensing

- Relicensed the core under GPL-3.0-only.
- Added a section 7 addon exception to `LICENSE` so third-party addons can keep
  their own licenses.
- Added generated dependency attributions in `docs/ATTRIBUTIONS.md`.

### Documentation

- Documented the Kitty transfer option.
- Aligned configuration, themes and roadmap with PNG/JPEG support.
- Corrected the theme layout and palette-style lists.

## 2026-11-06 — v1.0.3

### CLI

- Added machine output: `--json`, `--get`, `--list-modules`, `modules` and a
  stable JSON schema version.
- Added runtime overrides: `--layout`, `--theme`, `--modules`/`--only`,
  `--color`/`--no-color`, `--offline`, `--no-cache`, `--quiet`, `--verbose`,
  `--template` and `--format`.
- Added `doctor` with platform checks, `config validate|print|get|set`,
  shell completions, a man page and a unified `addon` command.
- Added JSON output to addon list/info, theme list and `update --check`.
- Added stable exit codes for config, network, addon, update and not-found
  failures.
- Moved the CLI into the modular `src/cli/` tree, including platform-specific
  doctor checks.
- Added CLI integration tests covering output modes, overrides, diagnostics,
  exit codes, completions and offline behavior.
- Added `docs/CLI.md` with the complete command, output, JSON and exit-code
  reference.
- Added config backup and restore: `--backup`, `--restore` and
  `config backup|restore`. Backups include the active theme and config-roulette
  routes, and restores write a pre-restore safety backup.
- Added `scripts/test-cli-sandbox.sh` for end-to-end CLI verification.
- Added JSON results for addon install, rollback and remove.
- Added `config unset`, `reset`, `edit`, `backups` and `prune`, array/index
  edits and comment-preserving nested value replacement.
- Extended backup/restore with gzip compression, passphrase encryption
  (Argon2id + XChaCha20-Poly1305), `--with-addons`, logo/ASCII assets, root
  remapping, restored-config validation, backup listing/pruning and
  timestamp-based latest selection.
- Extended templates with conditionals, loops and value filters.
- Added remote `theme search|info|install|update` and `logo list|preview`.
- Added `doctor --fix`, `schema`, `self-uninstall` and `update --rollback`.
- Added help/output snapshots and Windows CI test/clippy coverage.
- Added `paths`, `env` and `build-info` diagnostics commands.
- Added `doctor --bench` and `doctor --image`.
- Added `--log-level` and `--log-json` structured logging.
- Added complete help descriptions for every command group and subcommand,
  enforced by a test.

### Command addons

- Added the `command` addon family and `xfetch run` for plain-text CLI
  commands, with `--render` using the core layout and a separate command
  catalog repository.
- Added command catalog search, install, update, rollback, list, info and
  remove, plus JSON output for those actions.

### SDK and dependencies

- Adopted the xfetch SDK 0.3.1: `xfetch-api-common` 0.3.1 plus
  `xfetch-plugin-api`, `xfetch-extension-api` and `xfetch-effect-api` 0.3.1.
  The JSON wire protocol remains `1` and the WIT remains `0.1.0`.
- The matching `xfetch-guest-api` and `xfetch-command-api` 0.3.1 crates are
  published for addon authors; the core does not depend on them directly.

### Packaging

- Added crates.io metadata: `repository`, `homepage`, `documentation`,
  `readme`, `keywords` and `categories`.
- The crate description now starts with `Fast` instead of `A fast`.
- Documented `winget install xfetch` as a Windows installation method, with
  matching update and uninstall guidance.

### Layouts

- Added `layout: "right"`: the info column stays on the left and the ASCII
  or image logo is rendered on the right. Image logos use the same width and
  gap settings as the classic layout.
- Fixed the `right` layout: ASCII and image logos sit flush right, the
  configured gap always separates text from the logo, and the text column is
  skipped when an oversized image leaves no room.

### Addon management

- Installs now write an `.install.json` receipt beside each native or wasm
  addon. The receipt records the installed version, source, repository, path,
  catalog reference, SDK version and artifact SHA-256.
- Added `update` and `rollback` for plugins, effects and extensions:
  `--check` reports available versions, `--all` updates every installed addon,
  and `--force` rebuilds even when the catalog version is not newer. Native
  addons are rebuilt from their recorded source; wasm addons keep their
  artifact/build flow. The previous artifact and receipt are kept as `.bak`
  for rollback.
- Added `install --all` for plugins, effects and extensions to install every
  catalog entry, skipping already installed addons unless `--force` is used.
- Catalogs accept optional `repo`, `ref`, `sdk_version` and
  `min_xfetch_version` fields for source resolution and compatibility checks.

### Windows updater

- `xfetch update` now works on Windows. Prebuilt installs download the
  `.zip` release asset, verify `SHA256SUMS`, keep `xfetch.exe.bak` and replace
  the running executable with `self-replace`. winget installs are delegated to
  `winget upgrade --id Xfetch-cli.Xfetch`; source builds are rebuilt from their
  checkout instead of being replaced with the crates.io release.
- The PowerShell installers write `%LOCALAPPDATA%\xfetch\install.json`, so a
  prebuilt install, a source build and a manually copied binary are no longer
  confused even when they share a directory.

### Release

- Bumped the crate version to 1.0.3 and the installer examples to 1.0.3.
  The published v1.0.2 tag and its assets remain unchanged.


## 2026-11-03 — v1.0.2

### Security

- Updated `wasmtime` and `wasmtime-wasi` to 50.0.1 and `zstd`/`zstd-safe` to 0.13.4/7.4.0. This closes RUSTSEC-2026-0391, RUSTSEC-2026-0395 through RUSTSEC-2026-0406, RUSTSEC-2026-0420 and RUSTSEC-2026-0422 through RUSTSEC-2026-0424. `cargo audit --deny warnings` reports no vulnerabilities and no warnings.
- **Binaries built from v1.0.1 remain affected by these advisories; upgrade to v1.0.2.**
- The wasm runtime moves from the 48.x line to 50.0.1. The guest ABI and WIT worlds are unchanged; the wasm end-to-end suite is part of the release gate.

### Dependencies

- Updated `sysinfo` from 0.39.6 to 0.40.1 and adapted the fallible constructors and static getters (`System::new`, `new_all`, `new_with_specifics`, `name`, `os_version`, `kernel_version`, `host_name`, `uptime`) plus the `OsString` network interface names. No user-visible output changes.
- Migrated from `ureq` 2.12 to 3.5.1. The updater, public IP probe and wasm HTTP host now use `Agent::config_builder`, `Error::StatusCode`, `Body` readers and request-level timeouts. A local HTTP success test covers the wasm host path. No user-facing behavior change is intended.
- Updated the semver-compatible dependency graph with `cargo update` and bumped the manifest floors for `clap`, `console`, `image`, `serde`, `serde_json` and `wat`.
- Updated the GitHub Actions group: `actions/checkout` to 7.0.1, `actions/setup-python` to 7.1.0 and the pinned `dtolnay/rust-toolchain` commit. All actions remain pinned by commit SHA.

### Package counts

- Added `xpm`, `xp` and `xpm-aur` labels to the Linux package breakdown. They read only local installation state: xpm's database (`/var/lib/xpm/local`) and pacman's local database (`/var/lib/pacman/local`), which xpm mirrors its transactions into, so packages from both managers are counted once. `xp` is the installed subset from the native `x` repository; `xpm` is the shared total. The xpm-aur sidecar is intersected with that set so stale records are ignored. When the `pacman` binary is unavailable, the local database is counted directly instead of showing `unknown`. Remote catalogs are never queried and existing managers are unchanged.

### CLI

- Added `xfetch --list-layouts`, which prints every name accepted by `--layout`. Corrected the `--layout` help: `--gen-config` defaults to the `section` layout, and unknown names keep that fallback.

### Addon tooling

- `xfetch plugin`, `xfetch effects` and `xfetch extension` installs now print the configuration snippet required to enable the installed addon, along with its declared capabilities and limits.
- Added `list --verbose` and `info <name>` for plugins, effects and extensions. They report the manifest kind, runtime, version, capabilities, limits and whether the addon is enabled.
- Direct wasm files and URLs now accept `--name` and `--manifest` on install; directory and repository installs keep using their own name and manifest.
- Added `search` (alias `available`) for the remote plugin, effect and extension catalogs, with optional `--json` output and `XFETCH_PLUGIN_INDEX`/`XFETCH_EFFECT_INDEX`/`XFETCH_EXTENSION_INDEX` overrides.
- Added command aliases `plugins`, `effect`, and `extensions` for the existing command families.

### Release

- Bumped the crate version to 1.0.2 and updated the installer and verification examples to 1.0.2. The signature policy threshold remains v1.0.1.
- CI push triggers are limited to `main`; release branches are validated through their pull requests, avoiding duplicate runs.

## 2026-10-24 — v1.0.1

### Security

- Closed all RustSec advisories in the 1.0.0 dependency graph with `cargo update`: `wasmtime` and `wasmtime-wasi` 48.0.7, `rustls` 0.23.46, `rustls-webpki` 0.103.16, `webpki-roots` 1.0.11, `tokio` 1.54.1 and `yoke-derive` 0.8.4, plus the remaining semver-compatible transitive updates. `cargo audit` now reports 0 vulnerabilities and 0 warnings.
- **Binaries built from v1.0.0 remain affected by these advisories; upgrade to v1.0.1.** wasmtime stays on the 48.x line rather than jumping to 50.x, so the runtime behavior of existing wasm guests is unchanged.
- Wasm manifests accept an optional `sha256` field (64 hex characters). Digests are enforced on every wasm install path: downloaded `artifact_url`, direct local `.wasm` file, checked-in `artifact` and build-generated artifact. A mismatch aborts before any file is created or replaced, and a checked-in artifact never falls back to an unverified `artifact_url` alternative.
- `xfetch plugin install`, `xfetch effects install` and `xfetch extension install` accept `--sha256 <hex>`, which takes precedence over the manifest digest and is recorded in the installed sidecar. Supplying it for a native (non-wasm) source is now a hard error instead of a silent no-op.
- The manifest `sha256` field is documented as integrity-only (same origin as the artifact); a `--sha256` value from a trusted separate channel is the real provenance pin. Remote installs without either still work for compatibility, but print a prominent unverified warning.
- Remote installers sanitize the guest name used for temporary clone directories (`[A-Za-z0-9._-]`, no `.`/`..` or separators), create a fresh unique work directory (`0700` on Unix), reject empty or leading-`-` repository values and invoke `git clone --depth 1 -- <repo> <dest>` so repository values cannot be parsed as options. Direct URL installs validate the URL-derived guest name before using it in destination paths.
- Verified wasm artifacts are read once and written from the verified buffer atomically, so replacing the source path after verification cannot bypass the digest.
- Manifest build commands print the exact command and a warning that they run on the host, unsandboxed. Native plugin/effect/extension installs are labelled as unsandboxed in the install output and docs.
- Stabilized the PTY hangup test by marking its descriptors close-on-exec, owning them with RAII cleanup and waiting for the kernel hangup transition.

### Release and supply chain

- Added a keyless cosign signature for every release's `SHA256SUMS` (`SHA256SUMS.bundle`) plus GitHub build provenance attestations for the published archives.
- The release workflow now has a gate that verifies the tag is on `main`, the tag matches `Cargo.toml`, and runs `cargo test --locked` and `cargo audit --deny warnings` before building.
- The publish job verifies the cosign signature and every archive against `SHA256SUMS` before uploading; release assets are restricted to the expected filenames and permissions are split between build, sign and publish jobs.
- Added `security-audit.yml` running `cargo audit` 0.22.2 with `--deny warnings` on push, pull request and weekly schedules, plus weekly Dependabot updates for Cargo and GitHub Actions. All actions are pinned by commit SHA.
- Release builds use Rust 1.98.1 and `--locked`; checkouts no longer persist credentials.

### Installer and packaging

- `install-prebuilt.sh` now uses a portable SHA-256 implementation (`sha256sum`, `shasum -a 256` or `openssl`), so verification also works on stock macOS.
- `SHA256SUMS` is mandatory. Releases from v1.0.1 onward also require a `SHA256SUMS.bundle`; a missing or invalid signature aborts the install. The bundle-presence check runs before the cosign availability check, so a missing bundle is fatal even on machines where cosign is not installed. `--require-signature` makes cosign mandatory and `--allow-unsigned` is an explicit opt-out for missing bundles; `--no-checksum` disables both checks with a loud warning.
- The installer derives the version from the release `tag_name` (not from the asset filename), validates it, cross-checks `--version`, and selects the exact expected asset name. This closes the old-version/asset-spoof downgrade path.
- Remote artifacts without a digest still install for compatibility but print a prominent unverified warning.

### Windows

- `scripts/ci.ps1` is green on Windows again. The Unix-only updater helpers in `update/github.rs` and the `UpdateOptions::bin_dir` field are now `#[cfg_attr(not(unix), allow(dead_code))]`, and the Linux-only `bracket_content` GPU helper is `#[cfg_attr(not(target_os = "linux"), allow(dead_code))]`; the non-Unix prebuilt-update stub no longer uses a needless `return`. These are lint-only/platform-gated changes: Linux, macOS and WSL keep their existing code paths and behavior. Verified with Rust 1.98.1 and 1.99.1: `cargo fmt --check`, `clippy --all-targets -- -D warnings`, the 233-test suite and the release build all pass on Windows.

## 2026-09-18 — v1.0.0

- Fixed the live stats daemon losing the disk module on every platform: the default module lists said `"disks"` while the probe gate and renderer only know `"disk"`, so the module was silently skipped (Linux/macOS/Windows policies and `docs/DAEMON.md` now use `disk`).
- Both daemons (animated logo and live stats) now exit on their own when the terminal is closed: they run detached (`setsid`), so no SIGHUP arrives, and they used to linger as orphans rendering into a dead pty. They now poll stdout for the pty hangup and stop cleanly (terminal restored, PID/rows files removed).
- `xfetch | head` (or any consumer that closes the pipe early) no longer panics on the static render path: stdout write errors are ignored, matching the daemon and animation paths.
- Native plugins, effects and extensions now default to a 30 s timeout when `timeout_secs` is unset, matching the wasm manifest default, so an uncooperative guest can no longer hang the whole fetch; `0` disables the cap. Docs updated accordingly.
- Fixed the Windows PowerShell GPU fallback dropping the first GPU: the header line is only skipped for `wmic` output, and the parsing is now covered by tests.
- Updated the core dependencies to the 0.2.0 API crates (`xfetch-plugin-api`, `xfetch-extension-api`, `xfetch-effect-api`).
- Module colors now accept the same formats as the logo color: names, 256-color indexes (`"196"`) and hex RGB (`"#FF8800"`). The documented dark aliases (`DarkRed`, `DarkGrey`, ...) are accepted too, and unrecognized values fall back to white with a one-time warning.
- Installer writes are now atomic: binaries and manifests are staged in the destination directory and renamed over the target, so an interrupted install can no longer leave a truncated file (same pattern applied to `install-prebuilt.sh` and `install-prebuilt.ps1`).
- New `install-prebuilt.ps1`: Windows prebuilt installer that downloads the release ZIP, verifies its SHA256 and installs it per-user; `uninstall.ps1` and `install-prebuilt.sh` updated accordingly.
- `install-prebuilt.sh` now picks the musl build on musl distributions (Alpine), where the glibc prebuilt cannot run.

### Windows Native Probes (Performance)

- Windows no longer pays sysinfo's PDH setup: brand and nominal clock come from `HARDWARE\DESCRIPTION\System\CentralProcessor\0` (`ProcessorNameString`, `~MHz`), the logical processor count from `GetActiveProcessorCount` and the live clock from `CallNtPowerInformation(ProcessorInformation)` (`platform/windows/cpu.rs`). sysinfo opens one PDH counter per logical processor (~270 ms on a 16-thread machine) even when CPU usage is never read, so on Windows `System` is created with the memory refresh only (`system_refresh_kind()` in `info/mod.rs`); other platforms keep the full refresh.
- `datetime` reads `GetLocalTime` instead of spawning PowerShell (~200 ms), `battery` reads `GetSystemPowerStatus` instead of `wmic`/PowerShell (~280 ms, same `NN% [Charging|Charged|Discharging]` output) and `gpu` enumerates `EnumDisplayDevicesW` (deduplicated, ~1 ms) with the PowerShell/CIM probe kept only as a fallback. `wmic` (absent from Windows 11 24H2+) is no longer spawned.
- Configs starting with a UTF-8 BOM now parse: PowerShell 5.1 `Set-Content -Encoding UTF8` and Notepad write one, and xfetch used to fall back silently to the defaults.
- New `windows-sys` dependency under `[target.'cfg(windows)'.dependencies]` (already present in the dependency graph; other targets unaffected). All changes are Windows-only or `cfg(windows)`-gated: the shared files keep identical Linux/macOS behavior.
- Measured on Windows 11 26100 (Ryzen 7 7735HS, 16 threads), default config: warm fetch 575 ms → **~33 ms**, cold (cache cleared) 955 ms → ~650 ms (remaining cost is `winget list`, cached for 300 s afterwards); per module: datetime 219 → 24 ms, gpu 301 → 25 ms, battery 280 → 24 ms, cpu and memory 294 → 23 ms. Rendered values are unchanged.
- 197 tests pass on Windows. The four pre-existing Windows failures are unrelated to this work: the `plugin`/`extension` name tests use Unix paths without `#[cfg(unix)]`, the `atomic_fs` permission test hits the read-only-handle `sync_all` `Access Denied` bug in `copy_atomic`, and the wasm `exec` test spawns `echo` (a cmd builtin, not an executable).
- Fixed those pre-existing Windows failures (the note above is superseded): `copy_atomic` now flushes the staged file through a write handle (a read-only handle fails `FlushFileBuffers` with `Access Denied`, which aborted native plugin/effect/extension installs), and the `scoop` package probe runs `scoop.cmd` — the shim Scoop actually installs — instead of the bare name, since `CreateProcess` never resolves an extensionless `.cmd`. Both fixes are `cfg(windows)`-gated/branch-local; Linux and macOS keep their previous code paths.
- The two Unix-path name tests are now `cfg(unix)`-gated and the wasm `exec` test gets a `cmd /c` counterpart on Windows. Windows suite: 199 tests, 0 failures.
- Daemon mode and the live stats daemon are now implemented on Windows (`ui/win_daemon.rs`): the parent renders the first frame and spawns a worker copy of itself that inherits the console, `--daemon-stop`/`--daemon-live-stop` signal a named stop event (falling back to `TerminateProcess`) and the worker exits on its own when the shell leaves the console (`GetConsoleProcessList`, the pty-hangup equivalent). The live policy documented for Windows (5 s tick, battery excluded) is now actually compiled: `platform/windows/live.rs` was unreachable dead code under `#[cfg(unix)]` inside the Windows module. The Unix engine (`ui/daemon.rs`, `ui/live.rs`) is untouched. Tests: 208 (+9) plus end-to-end start/stop/self-exit checks on Windows.

### Dependency Updates

- `cargo update` brought every semver-compatible dependency to its latest: `clap` 4.6.7, `console` 0.16.6, `image` 0.25.10, `serde` 1.0.229, `serde_json` 1.0.151, `libc` 0.2.189, `tar` 0.4.46, `flate2` 1.1.10 and the rest of the transitive graph.
- Fixed `RUSTSEC-2026-0285` (rustls accepted TLS 1.3 handshake messages across encryption-level boundaries) with `rustls` 0.23.43 → 0.23.45, pulled through `ureq 2.12`; xfetch never uses rustls directly, so only `Cargo.lock` changed.
- Major bumps that compiled with no source changes: `base64` 0.22 → 0.23, `sha2` 0.10 → 0.11, `dirs` 6 → 7 and `sysinfo` 0.37.2 → 0.39.6. Rendering was smoke-tested on Linux after the sysinfo bump.
- `ureq` stays on 2.12: ureq 3 removes `AgentBuilder` and renames `Error::Status`, so the migration is deferred (it touches `update/github.rs`, `info/system.rs` and `wasm/host/http.rs`).
- Verified with `cargo fmt --check`, `clippy --all-targets -- -D warnings`, the full suite (218 + 6 e2e), a `--no-default-features` build and an OSV scan of the 347 registry crates in `Cargo.lock` (0 advisories).


## 2026-09-12 — v0.9.0

### WebAssembly guests

### Sandboxed wasm runtime

- New `wasm` feature (enabled by default) adds a wasmtime 48 + wasmtime-wasi runtime for plugins, effects and extensions. Detection is content-based (8-byte header), native plugins keep the existing subprocess path untouched, and `--no-default-features` builds without the runtime.
- Core modules (`wasm32-wasip1`) reuse the JSON protocol on stdin/stdout; components use the new `xfetch:runtime` WIT world with a typed `run` export and typed host imports.
- Capability manifests (sidecar JSON or an embedded `xfetch:manifest` custom section) with deny-by-default `http`, `exec`, `fs`, `env` and `args` grants; every artifact runs under a wall-clock epoch timeout, memory cap and output caps even without a manifest.
- Host operations for core modules: `http` (allowlisted, redirects re-checked per hop), `exec` (allowlisted, no shell, cleared environment), `log` and `version`, transported over a `host_call` ABI with guest-side allocator exports.
- Guest logging is now filtered: only `warn`/`error` lines print by default, and `XFETCH_WASM_LOG_LEVEL` (`off`..`debug`) controls the threshold.
- New `xfetch update` command: checks GitHub releases, detects how the binary was installed and only updates prebuilt installs in place (SHA256-verified, atomic replace with a single `xfetch.bak`); cargo installs go through `cargo install --force` and package-manager/local builds are never replaced. `--check` reports and exits 1 when an update exists.
- `xfetch wasm inspect|run|wit` tooling, wasm-aware installers (prebuilt artifact, `build` command, `artifact_url` or direct URL/single-file installs), sidecar-aware list/remove, and a fix for remote repository layouts nested under `plugins/plugins/`.
- `wit/xfetch-runtime.wit` vendored from the api repository with a sync test; component protocol docs in `docs/WASM.md`.
- Fixed the `swap` icon in the `--gen-config` template: a U+FFFD replacement character was replaced with the Nerd Font glyph `nf-md-swap_horizontal` (U+F04E1), and a regression test now rejects replacement characters, control characters and emoji in generated configs.
- Fixed a terminal-geometry divide by zero when a pseudo-terminal reports width 0.


## 2026-08-21 — v0.8.0

- Add suppor for crates.io with cargo install xfetch-cli.
- Start work to add release on winget and homebrew.

## 2026-08-21 — v0.8.0

### Dependency tree slimming (AVIF encoder removed)

- `image` is built with `default-features = false` and only the codecs the logo renderer actually uses (`png`, `jpeg`, `gif`, `bmp`, `ico`, `webp`, `tiff`). The AVIF **encoder** chain (`ravif` → `rav1e` → `rayon` → `crossbeam-epoch`) is gone — it fixed the one `cargo audit` vulnerability (RUSTSEC-2026-0204, invalid pointer dereference in `crossbeam-epoch`'s `fmt::Pointer`) and dropped the `core2`/`paste`/`anyhow` unmaintained/unsound warnings along with it. Dependency count went from 196 to 133 crates, zero vulnerabilities.
- `viuer` is used without the `print-file` feature (which re-enabled `image/default-formats` behind the back of the dependency config): the logo is now loaded with `image::open` and rendered with `viuer::print` (`ui/logo.rs`). Behavior is byte-for-byte identical for the supported formats (`.png`, `.jpg`, `.jpeg`); `.svg` falls back to no logo, exactly as before.
- The `xfetch-plugin-api`, `xfetch-extension-api` and `xfetch-effect-api` git dependencies are pinned to a commit (`rev`) instead of tracking the mutable `main` branch, so fresh builds without a lockfile resolve to a fixed API.

### Public IP over HTTPS

- The public IP probe (`info/system.rs`) now speaks TLS (`ureq` + rustls, Mozilla roots): `ifconfig.me`, `api.ipify.org` and `icanhazip.com` are queried over `https://` instead of plaintext port 80, so a network MITM can no longer inject a fake address.
- The response is validated strictly: the body must parse as a real `IpAddr` (IPv4 or IPv6); HTML error pages, empty bodies and junk are rejected instead of being displayed. The body read is capped at 64 bytes and redirects are not followed (a redirect to `http://` would silently downgrade the request). Hosts are still queried in parallel with a 3 s connect / 5 s read timeout.

### Logo catalog hardening

- Fetched logo art (`logos.rs`) is now rejected if it contains any control characters other than `\n`/`\t` — in particular ANSI escape sequences (`\x1b`, C0/C1 controls). A compromised catalog or `XFETCH_LOGOS_URL` mirror can no longer deliver terminal escape payloads (OSC clipboard, etc.): the art falls back to the built-in default logo.
- 147 tests, clippy clean.

## 2026-08-20 — Bugfix

### Battery detection on Linux (wireless peripherals)

- Linux battery detection no longer counts peripheral batteries (e.g. Logitech HID++ wireless mice/keyboards) as system batteries. Previously any `/sys/class/power_supply/hidpp_battery*` entry was averaged into the battery percentage/status, so a wireless mouse could make the battery read `[Discharging]`/`[Unknown]` instead of the laptop's real state. The probe now requires `type = Battery` and excludes `scope = Device` (peripherals), while real batteries (`BAT*`) are unaffected. Reported by **smashedbanan** (#179).

## 2026-08-20 — v0.7.0

### Configurable Labels and Value Formats

- New `labels` config map renames the key shown per module (`"cpu": "procesador"`), in **every layout** (classic and variants, compact, minimal, section, section-box, tree, custom-x). An empty string hides the key — icon-only row. Colors keep using the raw module key, so renaming never breaks the color.
- New `formats` config map replaces a module's value with a template: `{field}` placeholders are substituted per module. Every module exposes `{value}` and `{key}`; structured modules add more fields:
  - CPU: `{brand}`, `{model}`, `{cores}`, `{freq}`
  - GPU: `{name}`, `{vendor}`, `{model}`, `{vram}`
  - memory/swap: `{used}`, `{total}`, `{percent}`; disk adds `{fs}`
  - os: `{distro}`, `{version}`, `{arch}`, `{wsl}`
  - packages: one field per manager (`{pacman}`, `{aur}`, ...), plus `{count}`, `{manager}`, `{managers}`
  - battery: `{percent}`, `{state}`; uptime: `{days}`, `{hours}`, `{mins}`; datetime: `{date}`, `{time}`
  - Unknown fields render empty; `{{` and `}}` escape literal braces.
- No hardcoded output: the default template is `{value}` for every module, so existing configs and output are byte-for-byte unchanged. Formatting happens once in `prepare_render_tree` (`info/format.rs`), so every layout and the daemons (animated-logo and live) see the same values.
- GPU field extraction is per platform, where the probe output lives: Linux parses the `lspci` bracket description, Windows the `Name`/CIM value, macOS the `system_profiler` chipset model (`platform/<os>/gpu.rs`); the shared rules (vendor detection, VRAM, model cleaning) live in `platform/shared/gpu.rs` with tests.
- Documented in `docs/submodules_configuration.md` (linked from CONFIGURATION.md and the README).
- 141 tests, clippy clean.

## 2026-08-19 — v0.6.0

### Themes

- `theme set` no longer rewrites the whole config: it edits only the `theme` key, preserving comments, formatting and the rest of the file (single quotes and bare keys supported).
- Theme format simplified: themes declare only what they change. Icons were removed from theme files and from `theme export` — they are a per-user font choice, filled from the defaults. New `logo_color` field colors the ASCII logo; `colors` already covers any module key, including `plugin:<name>` entries.
- New `logo_colors` field: per-row logo coloring (array of colors, cycled by row) — works for static logos and animation frames.
- 86 tests, clippy clean.

### Windows: Package Counter and Probes

- `winget` now counts only packages installed via winget (`--source winget`); before it counted every registered app (ARP/MSIX included). Chocolatey was removed from the core probes (it comes back as a plugin later).
- Shell detection walks the parent process chain instead of trusting `PSModulePath`, so `cmd.exe` is no longer reported as PowerShell; `local_ip` prefers the physical adapter (vEthernet/WSL/Hyper-V skipped); Windows version → logo mapping uses build numbers (`10.0.17763` is no longer matched as Windows 7).
- GPU/battery/datetime probes hardened (`-NoProfile -NonInteractive`, UTF-8 output, exit-status checks); `expand_path("~")` no longer panics; the localized winget "no packages" message is no longer counted; `--daemon` prints a warning on Windows; zero-capacity disks are skipped.

### Plugin and Extension Timeouts

- New top-level `subprocess.rs` (shared by probes, plugins and extensions): bounded pipe drains — grandchildren holding the pipe (winget COM server, etc.) can no longer hang xfetch — plus stdin support for the plugin protocol and process-tree kill (Windows via `taskkill` in `platform/windows/process.rs`).
- Optional per-plugin `timeout_secs` in the config (`info_plugins`, `config_providers`, `logo_animation`): the core kills the process when exceeded. Opt-in — behavior is unchanged when unset. Plugins/extensions also declare their own budget via the new `with_timeout` API helper (see xfetch-cli/api).
- All Windows-specific logic is consolidated under `src/info/platform/windows/` (`battery`, `datetime`, `gpu`, `network`, `packages`, `process`, `shell`, `software`, `version`); `info/software.rs` and `info/system.rs` dispatch to it.
- 79 tests, clippy clean.

### macOS and Linux: Per-Platform Modularization

- **macOS** now mirrors the Windows layout: `platform/macos/version.rs` (version → logo mapping, e.g. macOS 15 → sequoia), `platform/macos/software.rs` (`get_shell_info`/`get_desktop_info`, Aqua no longer inline in `info/software.rs`), `platform/macos/network.rs` (`local_ip` prefers the physical adapter — utun/tap/bridge/AWDL/Tailscale skipped).
- **Linux** gets `platform/linux/os_release.rs` (`/etc/os-release` parsing moved out of `logos.rs`) and `platform/linux/network.rs` (`local_ip` prefers the physical adapter — docker0/veth/br-/virbr/tun/tap/Tailscale skipped).
- **Arch package split**: `pacman` counts only official packages (`pacman -Qn`) and a new `aur` entry counts AUR/manual installs (`pacman -Qm`). Running `yay -Qq`/`paru -Qq` alongside pacman double- or triple-counted the same set (AUR packages are installed via pacman); helpers are no longer probed. The pacman database fast-path was dropped since it holds official + AUR together. Gentoo `portage` count is now displayed (it was computed but never surfaced). `PackageCheck` became a struct with a distinct `label`, Linux-only. No changes to other distros.
- `logos.rs` has no `#[cfg(target_os)]` anymore: `detect_os_ids` and `logo_category` moved to `platform/mod.rs`; the Windows logo mapping still lives in `platform/windows/version.rs` (unchanged).
- `get_local_ip_info` is dispatched through `platform::get_local_ip_info` like the other probes; `info/system.rs` no longer carries per-OS `#[cfg]` blocks. Windows behavior is untouched.
- 94 tests, clippy clean (Linux CI unchanged).

### Live Stats Daemon (`daemon_live`)

- New live stats daemon, sibling of the animated-logo daemon (`ui/daemon.rs` is untouched): pins the fetch at the top of the terminal and re-probes a lightweight module subset every `daemon_live_refresh` seconds, re-rendering with fresh values. Activation is config-only (`"daemon_live": true`); `--no-daemon-live` disables it from the terminal and `--daemon-live-stop` stops it (own pid file `daemon_live.pid`).
- Per-OS refresh policy lives in the new `platform/<os>/live.rs`: Linux refreshes 7 modules every 2 s, macOS every 3 s, Windows every 5 s (battery excluded by default — it spawns `wmic`/PowerShell). `daemon_live_modules` overrides the set.
- When `logo_animation` is configured the logo keeps animating while the content refreshes live; otherwise it is static. The engine lives in `ui/live.rs` and reuses the existing `print.rs` builders and probes — no existing rendering/probe code changed.
- **Hot reload**: `daemon_live_reload` (or `--daemon-live-reload`) watches the config file and the active theme (mtime) and re-applies modules, colors, layout, logo and refresh cadence without restarting; config providers (extensions) re-run on each reload. Disabled by default.
- 103 tests, clippy clean.

### Effects (Intro Animations)

- New **effects** category: installable intro animations over the info lines. The core renders the content, sends it to an effect binary (`xfetch-effect-<name>`, protocol `xfetch-effect-api`), and plays the returned frames before settling on the final content. Opt-in via `"effects"` in the config — a missing binary or bad response falls back to the plain fetch (no behavior change).
- New `xfetch-effect-api` crate in `xfetch-cli/api` (`EffectRequest`/`EffectResponse`, validation, IO/timeout helpers) + a reference `decrypt` effect in `crates/effect-api/examples/decrypt-effect.rs`. The `xfetch-cli/effects` repo will host effect implementations.
- Core wiring: `src/effects/` (binary resolution + runner), `"effects"` config block, `print_effect_output` (plays effect frames over the content, then settles), and `ui/logo.rs::build_logo_frames` (shared logo-frame builder, also used by the live daemon). Nothing existing was removed.
- 106 tests, clippy clean.

### Effects Repository

- New `xfetch-cli/effects` repository: workspace mirroring `plugins` (one crate per effect, binary `xfetch-effect-<name>`). The `decrypt` effect lives there (`effects/decrypt`) as the reference implementation of the protocol.
- New CLI subcommand `xfetch effects install|list|remove` (mirrors `plugin`): `install` builds from a local path or clones the effects repo (default `github.com/xfetch-cli/effects`, override with `--repo`/`XFETCH_EFFECT_REPO`) and copies the binary to `~/.config/xfetch/effects/`.
- Docs: `docs/EFFECTS.md` (install, config, protocol, writing effects).

### Effects: Chaining + Glitch + Shared Lib

- `"effects"` now accepts a **single effect or a list** — effects play in sequence (glitch → decrypt → ...). The core runs each effect on the rendered lines and plays the frames one after another before settling (untagged deserialization keeps existing single-object configs working).
- New `glitch` effect in `xfetch-cli/effects` (`effects/glitch`): stuttery scrambled flicker with deterministic "corruption bursts", settling on the real text.
- New shared crate `effects/effects-lib` (`xfetch-effects-lib`) in the effects repo: ANSI-safe tokenizer + reveal helpers, used by `decrypt` and `glitch` (no effect reimplements the tokenizer).
- 106 tests core + effects tests, clippy clean.

## 2026-08-18 — v0.5.0

### Per-Platform Package Counters

- **Windows**: `winget` support added (`winget list --include-unknown --disable-interactivity --accept-source-agreements`, 20 s timeout for slow first runs); `choco list --local-only` no longer miscounts — its "X packages installed." summary line is skipped; `scoop list` counts rows instead of subtracting a fixed header offset.
- **macOS**: `brew list --formula` output is parsed defensively (empty lines, `==> ...` notices and any whitespace noise are ignored), fixing counts that broke on Homebrew output variations.
- **Linux**: `yay` and `paru` (Arch AUR helpers) added to the probes, alongside `pacman`.
- Separation is kept per OS folder (`platform/{linux,macos,windows}/packages.rs`), each deciding commands, args and timeouts; the pure output parsers moved to `shared/packages.rs` (`count_scoop_output`, `count_choco_output`, `count_winget_output`, `count_brew_output`) so their tests run on any platform's local CI — +4 tests, 82 total.
- Cleaned up cfg gating so the cross-target checks (`cargo check --target` for Windows and macOS) are warning-free: Linux-only machinery (`PackageCheck`, `run_package_checks`, `run_package_check_with_timeout`) is `cfg(target_os = "linux")`.

## 2026-08-18 — v0.5.0

### No More `configs/` Folder

- The `configs/` directory was removed from the repo: the `--gen-config` template is now embedded in the binary (`GEN_CONFIG_TEMPLATE` const), and the installers (`install.sh` / `install.ps1`) generate the first config by running `xfetch --gen-config` instead of copying a file.
- `--gen-config` now ships the **`section`** layout by default (the same default the installers used to copy: grouped Hardware/Software/Session modules); `--layout pacman` and any other layout remain available via the flag. Offline installs fall back to the template without logo, and existing configs are never overwritten.
- `docs/INSTALLATION.md` manual setup example updated to `xfetch --gen-config`.

### Layout Flag in `--gen-config`

- New `--layout <name>` flag: generates the config with a different layout, e.g. `xfetch --gen-config --layout pacman` or `--layout tree`. Accepts any known layout (`default`, `side-block`, `tree`, `section`, `section-box`, `custom-x`, `compact`, `minimal`, `pacman`, `box`, `line`, `dots`, `bottom_line`, `horizontal`, `bottom`); the template ships as `section` (see the `configs/` removal entry above), so that remains the default.
- Unknown layout name: warns and keeps `pacman`. Composable with `--logo` (`--gen-config --layout tree --logo arch`).
- `LAYOUT_NAMES`/`is_known_layout()` exported from `ui/layout.rs` as the single source of truth for valid names.
- 78 tests, fmt and clippy `-D warnings` clean.

### Version Bump

- Crate version bumped from 0.4.0 to **0.5.0**: all 2026-08-18 entries below are part of this release (performance rounds, WSL presentation, package managers, parallel plugins, distro logos and the `--logo` flag).

### Logo Override in `--gen-config`

- New `--logo <id>` flag: embeds a specific logo in the generated config, overriding the detected OS/distro — e.g. `xfetch --gen-config --logo arch` on Ubuntu, or `--logo windows-11` / `--logo macos-ventura` for other OSes. Resolved on its own against the catalog (ids and aliases, case-insensitive).
- Unknown `--logo` id: warns and falls back to the generic logo of the current category, saved as `default.txt`; total failure (no network, catalog error) warns and writes the template unchanged. Automatic detection keeps its silent fallback.
- 78 tests, fmt and clippy `-D warnings` clean.

## 2026-08-18 — v0.5.0

### Distro Logos in `--gen-config`

- `--gen-config` now fetches the ASCII logo of the detected OS/distro from the new **xfetch-cli/logos** catalog (`raw.githubusercontent.com/xfetch-cli/logos/main`): index → resolution → raw art file, via `curl` with a 10 s timeout, validated (64 KB cap, no NUL bytes, sane line width).
- Detection: Linux reads `ID` + `ID_LIKE` from `/etc/os-release` (resolution: exact ID → each ID_LIKE token in order → category default, all case-insensitive against ids and aliases); macOS and Windows resolve their base id plus a version-specific logo when `os_version()` maps (`macos-ventura`, `windows-11`, ...).
- The fetched art is persisted to `<config_dir>/xfetch/logos/<distro-id>.txt` and the generated config gets `"ascii": "<path>"` (the existing config field for ASCII art files). `XFETCH_LOGOS_URL` overrides the base URL (testing forks/mirrors).
- **Fallback**: any failure (no network, catalog error, invalid art, missing file) writes the template unchanged — the previous behavior, including no runtime/daemon changes. Verified end-to-end: Ubuntu art renders in the pacman layout; unreachable URL falls back with no `ascii` field.
- Tests: +6 (os-release parsing, entry resolution by id/alias/ID_LIKE/case, art validation) — 78 total, all passing; fmt and clippy `-D warnings` clean.

## 2026-08-18 — v0.5.0

### Smarter sysinfo Initialization (Probe Slimming)

- `System::new_all() + refresh_all()` replaced with `System::new_with_specifics(RefreshKind::nothing().with_cpu(CpuRefreshKind::everything()).with_memory(MemoryRefreshKind::everything()))`: the old call also walked every process — which xfetch never reads — measured ~40× slower on WSL (43 ms vs 1 ms). `os`, `kernel`, `hostname` and `uptime` are sysinfo statics and no longer require a `System` instance at all; only `cpu`, `memory` and `swap` create one.
- The three sysinfo containers (`System`, `Disks`, `Networks`) are now initialized concurrently in a `thread::scope` instead of serially.
- Benchmark label updated to reflect the parallel section contents (`Parallel (probes)`).
- Measured on WSL: cold full fetch 0.054 s → **0.008 s** total (originally 8.6 s). Values unchanged: `716 (dpkg)`, CPU/memory/swap/disk, `2026-08-18 10:18:27`, `Ubuntu 24.04 x86_64 (WSL)`.
- 72 tests, fmt and clippy `-D warnings` clean.

## 2026-08-18 — v0.5.0

### WSL Presentation, More Package Managers, Parallel Plugins

- **WSL-aware OS display** — new `src/info/platform/wsl/` folder (compiled on Linux, dispatched at runtime since WSL *is* Linux). `is_wsl()` reads `/proc/version` (kernel announces "microsoft", works for every distro inside WSL: Ubuntu, Debian, Arch, openSUSE, Alpine WSL, ...); `decorate_os()` applies the configured style. New config key `os_wsl_style`: `off` ("Ubuntu 24.04 x86_64"), `minimal` (default: "... (WSL)"), `full` ("... (WSL 2, WSLg)" — WSL version from the kernel string, WSLg from `/mnt/wslg` or `WAYLAND_DISPLAY`). Unknown config keys are ignored, so existing configs are unaffected.
- **Void and Gentoo package support** — new db-reads: Void (`/var/db/xbps/` per-package dirs, dot-prefixed partial installs excluded) and Gentoo (`/var/db/pkg/<category>/<package>/`, two-level count, matches `qlist -I`). Void also gets an `xbps-query -l` command fallback. Coverage now spans Debian/Ubuntu, Arch, Alpine, Fedora/RHEL/openSUSE (rpm command, binary db), Flatpak, Snap, Nix, Void and Gentoo.
- **Plugins run in parallel — API untouched** — `load_plugin_info()` spawns one thread per plugin (each plugin is an independent subprocess, so no shared state) and the whole load moved into the main parallel section of `Info::new`. Verified: two 1 s plugins complete in ~1.2 s instead of ~2.1 s serial. The `xfetch_plugin_api` JSON protocol is unchanged; no existing plugin needs any modification.
- Tests: +4 WSL (`is_wsl` consistency, `decorate_os` off/no-op, style fallback), 72 total, all passing; fmt and clippy `-D warnings` clean.

## 2026-08-18 — v0.5.0

### Performance Round 2: Database Reads, PATH Pre-check, Full Parallelism

- **Package counts from distro databases instead of subprocesses** (`linux/packages.rs`): `dpkg` (`/var/lib/dpkg/status` `Package:` lines), `pacman` (`/var/lib/pacman/local/` dirs), `apk` (`/var/lib/apk/db/installed` `P:` lines) and `flatpak` (system `/var/lib/flatpak/app/` + user `~/.local/share/flatpak/app/` dirs) are read directly — world-readable files that mirror exactly what `dpkg --get-selections`, `pacman -Qq`, `apk info` and `flatpak list --app` report, in microseconds instead of a spawn. The commands remain as automatic fallback when a database is unreadable or missing; `rpm`, `snap` and `nix-env` stay command-based (binary databases / profile symlinks). Breakdown order and format are unchanged.
- **PATH pre-check before spawning any probe** (`shared/commands.rs`): `run_cmd_with_timeout()` now verifies the binary is reachable through PATH before spawning, skipping the execvp search. WSL Windows mounts (`/mnt/c`, `/mnt/d`, ...) are excluded from the search: stat()ing those 9p/drvfs mounts makes a failed spawn cost hundreds of milliseconds. Semantics match execvp for all remaining PATH entries, so no probe that would succeed is ever skipped; applies to every command probe (GPU, battery, datetime, packages) on Unix.
- **`battery` and `datetime` moved into the parallel section** (`info/mod.rs`): previously fetched serially after the GPU/packages/IP block, each with its own 10 s timeout; now they join the parallel scope (a real win on macOS `pmset`/`system_profiler` and Windows `wmic`/`powershell`, which are slow).
- **Public IP hosts queried in parallel** (`system.rs`): `ifconfig.me`, `api.ipify.org` and `icanhazip.com` used to run sequentially (up to 9 s offline at 3 s per host); now all three fire at once and the first success wins.
- Measured on WSL (snapd off): cold full fetch 0.26 s → **0.047 s**; cold `packages` module 0.23 s → **0.002 s** (originally 8.7 s). Output is identical: `716 (dpkg)`, `1 hour, 44 mins`, `2026-08-18 09:47:28`, etc.
- Tests: +5 (`is_windows_mount`, `binary_reachable`, `count_lines_with_prefix`, `count_dirs`, `db_counts_preserve_check_order`) — 68 total, all passing; fmt and clippy `-D warnings` clean.

## 2026-08-18 — v0.5.0

### Package Counter Speedup

- Fixed `run_package_checks()` running every package-manager probe in series: the per-check `handle.join()` inside `filter_map` waited for each command before spawning the next, so cold package counts took the sum of all probes instead of the slowest one. All probes are now spawned first and joined after, cutting cold time on multi-manager systems dramatically.
- Removed the duplicated package scan: `get_packages_info()` (which re-ran the whole breakdown internally) plus a second `get_packages_breakdown()` call in `src/info/mod.rs` meant every cold fetch ran all package checks twice. The breakdown now runs once and the display string is derived from it via `packages_info_from_breakdown()`. The redundant `get_packages_info()` was deleted.
- Snap socket pre-check: on systems where `snap` is installed but the snapd daemon is not running (e.g. WSL), `snap list` blocks forever on the snapd socket and costs the full 3 s timeout per scan. `get_packages_breakdown()` on Linux now skips the `snap` probe entirely when neither `/run/snapd.socket` nor `/run/snapd-snap.socket` exists — an instant, subprocess-free check; the count would be zero anyway. Snap still counts where snapd actually runs.
- Windows `run_package_checks_with_adjustment()` got the same spawn-all-then-join fix.
- Measured on a WSL system with snapd off: cold `packages` module 8.7 s → 0.23 s (~38× faster); the earlier 3 s `snap` timeout is gone and the parallel section no longer runs probes twice.
- No config, layout, theme, or daemon behavior was changed. Tests updated: `test_get_packages_not_empty` builds the string from the breakdown, new `test_snapd_socket_precheck_skips_snap` guards the socket probe — 63 tests, all passing.

## 2026-08-17 — v0.4.0

### External Command Timeouts (hang fix)

- Fixed xfetch hanging before rendering on systems where `snap` is installed but the snapd daemon is not running (e.g., WSL): `snap list` blocks forever on the snapd socket, and `count_packages_linux()` waited on that thread inside `thread::scope`, so the whole fetch never printed.
- Added `run_cmd_with_timeout()` in `src/info/platform/shared/commands.rs`: runs a command with piped stdout/stderr and a deadline, kills the process when it expires and returns `None` instead of blocking forever; stdin is closed (`Stdio::null`) so commands can no longer wait on terminal input.
- Timeouts are per command, carried as a `(&str, &[&str], Duration)` tuple (`PackageCheck`), so each platform tunes its own commands independently: `snap` 3 s (the pathological case), package managers (`pacman`, `dpkg`, `rpm`, `flatpak`, `apk`, `nix-env`, `brew`, `scoop`, `choco`) 10 s, hardware probes (`lspci`, `pmset`, `wmic`, `powershell`) 10 s, `system_profiler` 30 s (macOS, notoriously slow), `date` 10 s.
- Windows: the `wmic` → `powershell` GPU/battery fallback now also triggers when `wmic` times out (previously only on spawn errors).
- Added cross-platform test `test_cmd_timeout_kills_hanging_command` (`sleep` on Unix, `timeout` on Windows) proving a hanging command is killed within the deadline — 62 tests total, all passing.
- No config, layout, theme, plugin, extension, or daemon behavior was changed.

### Platform Separation (`src/info/platform/`)

- New per-OS folder structure: `src/info/platform/{linux,macos,windows}/` plus `shared/` for platform-agnostic machinery — the first step toward per-platform code that is only compiled on its own OS.
- Contract: every OS folder exposes the same functions (`get_gpu_info()`, `get_battery_info()`, `get_datetime_info()`, `get_packages_breakdown()`), and `platform/mod.rs` re-exports the active one via `#[cfg(target_os)]`; the rest of the code calls `info::*` and never sees the OS.
- Moved GPU detection (lspci / system_profiler / wmic+powershell), battery (sysfs / pmset / wmic), datetime (date / powershell) and the per-OS package-manager tables into their platform folders.
- `shared/` keeps only the mechanism: `commands.rs` (command runner with timeout) and `packages.rs` (probe runner, `PackageCheck` type, per-command timeouts, `get_packages_info`).
- `hardware.rs` now holds only cross-platform sysinfo probes (cpu, memory, swap, disk); `software.rs` only env-var detection (shell, terminal, desktop, user); `system.rs` only sysinfo/network probes (os, kernel, hostname, uptime, IPs).
- The unused `Components` battery probe was dropped (the battery value no longer depends on it).
- Tests moved with the code: per-OS detector tests (`test_linux/macos/windows_detectors_safe`), per-OS datetime tests, package-machinery tests in `shared/packages.rs`, and command-runner tests in `shared/commands.rs`.

### Local CI

- Added `scripts/ci.sh` (Linux/macOS) and `scripts/ci.ps1` (Windows): run `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` and `cargo test` locally.
- GitHub Actions workflows (`rust-tests.yml`, `roadmap-sync.yml`) now trigger only manually (`workflow_dispatch`) — no runs on push.
- Fixed pre-existing rustfmt drift (`cargo fmt --all`) and clippy warnings in `ui/logo.rs`, `ui/nodes.rs`, `ui/renders.rs`, `ui/daemon.rs` so the local CI passes cleanly.

## 2026-08-15 — v0.4.0

### XDG_CONFIG_HOME Support (macOS fix)

- Added `config_dir()` helper in `src/config.rs`: prefers an absolute `XDG_CONFIG_HOME`, falling back to `dirs::config_dir()` — on macOS with `XDG_CONFIG_HOME` set, configs are now read directly from `~/.config/xfetch/` instead of `~/Library/Application Support/xfetch/`.
- Applied the helper to `default_config_path()`, `default_themes_dir()`, `resolve_theme_path()`, plugin lookup (`default_plugin_dir`), extension lookup (`default_extension_dir`, `find_extension_binary`), and daemon state files (`daemon.pid`, `daemon.rows`).
- Added `config_search_dirs()`: looks up the XDG dir first, then falls back to the platform default dir. `find_plugin_binary()`, `find_extension_binary()`, and `resolve_theme_path()` search both, so existing installs in the legacy dir keep working without reinstalling.
- Fixed daemon silent exit on macOS: with `XDG_CONFIG_HOME` set, the daemon previously could not find plugins installed in the legacy dir, so `prepare_frames()` returned `None` and `--daemon` exited with code 0 without forking. The legacy-dir fallback restores plugin discovery.
- Behavior on Linux and Windows is unchanged: without `XDG_CONFIG_HOME`, `config_search_dirs()` resolves to a single directory (the same one `dirs::config_dir()` returns).

### Section-Box Layout (`"layout": "section-box"`)

- New layout that renders a bordered box per module group: `╭─ Title ─╮` header, `│` rows, `╰───╯` footer, with the title embedded in the top border.

### Keys and Logo Options

- New `show_keys` config option (default `false`): renders `key: value` in the icon-style layouts (classic, section, compact, custom-x, box variants) instead of only the icon — opt-in, no visual change for existing configs.
- New `key_width` config option: pads the key to a fixed number of columns so values align vertically (applies wherever keys are shown, including `section` and `minimal`).
- New logo options: `logo_color` (ANSI color name applied to the ASCII logo), `logo_padding` (leading spaces before the logo), and `logo_type` (`"auto"` by extension, `"ascii"` forces text rendering, `"image"` forces image rendering).
- `logo_color` now supports names (`"Cyan"`), 256-color indexes (`"196"`), and hex RGB (`"#FF0000"`) via the new `color_sgr()` helper, and it also applies to animated logos (plugin frames) through the new `logo::apply_logo_style()` — previously animation frames bypassed the color.
- Added `color_code_from_name()` helper in `src/ui/renders.rs` and unit tests for keys and logo options (61 tests total).
- Each box measures its own content width (ANSI-stripped) so borders align per group; groups are separated by a blank line.
- Nested groups render as boxes inside boxes (recursive `render_group_box`); top-level modules outside groups render as plain lines.
- Added `render_section_box()`, `render_group_box()`, `render_section_row()` in `src/ui/renders.rs` and registered the layout in `src/ui/layout.rs` — existing layouts are untouched.
- Added unit test `test_render_section_box_groups` covering border presence and alignment.

### Custom-X Layout (`"layout": "custom-x"`)

- New fully customizable layout: every border line is a literal template the user writes in the `custom_x` config object — top, bottom, left, right, group titles, internal dividers, and extra header/footer lines.
- Templates support two placeholders: `{fill}` repeats the `fill` character until the line reaches the box width (templates without `{fill}` are extended with `fill`), and `{title}` is replaced with the current group title.
- `divider_between` controls internal separators (`"groups"`, `"modules"`, or `"none"`); `padding` controls the space between borders and content; group title and divider templates are independent.
- `module_top` / `module_bottom` wrap every module row in its own box (rendered around each line), so a single outer frame can group everything while each module stays individually enclosed.
- Fixed row alignment: content rows now pad inside the right border, so `left`/`right` borders land exactly on the box edge.
- New `custom_x.width` option: `"auto"` (default, content-sized), `"full"` (stretches the box to the end of the terminal line, accounting for the logo column), or a fixed number of columns.
- New `custom_x.full_margin` option (default 2): how many cells `"full"` keeps free at the right edge of the terminal, avoiding the wrap column on narrow terminals; the small-terminal content fallback from `print_output` is now also applied when computing the stretched width, keeping both paths consistent.
- Added `src/ui/custom_x.rs` (new module with its own types and renderer, 7 unit tests) and a new `custom_x` field on `Config` (additive, defaults to `None`); registered the layout in `src/ui/layout.rs` — no existing layout or config behavior changed.

## 2026-08-13 — v0.4.0

### Daemon Mode (`--daemon`)

- **Daemon mode** (`--daemon` / `"daemon": true`): forks to the background, writes its PID to `~/.config/xfetch/daemon.pid` and exits immediately — the shell prompt returns instantly while the animation loops pinned at the top. Stop it with `xfetch --daemon-stop`.
- Pins the logo in a fixed scroll region (`SetScrollRegion`/`ResetScrollRegion`) and draws each row with absolute `MoveTo(0,row)` + cursor save/restore, so command output scrolls below the pinned block.
- Each frame is emitted as a single atomic `write_all` and the user's cursor is restored after every frame — typed input is never yanked away.
- The scroll region is re-asserted every frame (the shell may reset it) and `SIGWINCH` resizes are detected, recomputing geometry and redrawing.
- `stop_daemon()` validates the PID via `/proc/<pid>/comm` before signaling (avoids killing a recycled PID); the daemon also writes `daemon.rows` (pinned height) next to `daemon.pid`.
- The child uses `setsid()`, installs SIGINT/SIGTERM/SIGHUP handlers and exits cleanly (cursor shown, scroll region reset, PID file removed); the module is gated with `#[cfg(unix)]`.
- Added `src/ui/daemon.rs` and `src/ui/frames.rs` (shared, unit-tested frame loading); refactored `src/ui/print.rs` to share `compute_frame_geometry()`/`render_frame()` between the one-shot animation and the daemon; added `SetScrollRegion`/`ResetScrollRegion` ANSI commands and a direct `libc` dependency.

## 2026-07-25 — v0.3.0 (evening)

### Image Rendering Overlap Fix (Kitty)

- Diagnosed root cause: viuer renders kitty images with `z=0` (on top of text) using inaccurate cell ratio (1:2 vs 1:2.2+), and the cursor was mismanaged because kitty protocol doesn't advance the cursor after image placement
- Replaced `MoveUp`/`MoveToColumn` pattern with `SavePosition`/`RestorePosition` in `get_logo_data()` — cursor always returns to the correct starting row regardless of protocol used
- Added `logo_gap: Option<u32>` config field — configurable gap between image and text (default 12 cols, user configs set to 3)
- Added `logo_kitty: Option<bool>` config field — toggles native kitty protocol (`true`, default) vs half-block rendering (`false`) for kitty terminals
- Fixed `print_stacked_output()` to handle image-only logos (was ignoring `image_printed=true` with empty `ascii_lines`, causing text to overlap image in vertical layouts)
- Improved auto-logo-width: `0.28 * term_width` (was `0.18`), clamped `[12, 42]` (was `[12, 30]`)
- Removed absolute `MoveTo(0, bottom)` cursor positioning at end of print functions that assumed output started at row 0
- Gap calculation in `print_output()` and `print_animated_output()` now uses `config.logo_gap`
- Added overlap detection fallback: if text column leaves < 10 cols for content, reduces gap to minimum usable
- Updated all 100 image-based config-roulette configs with `logo_gap: 3` and `logo_kitty: true`
- Added `image` crate dependency (already transitive via viuer, now direct for potential future use)
- Explored and rejected custom kitty renderer with `z=-1` due to kitty cell reservation behavior

## 2026-07-25 — v0.3.0 (morning)

### Responsive Image & Text

-  Added `logo_width` / `logo_height` fields to Config for explicit image sizing in columns
-  Auto-responsive image width: when `logo_width` is unset, calculates from terminal size (28% width, clamped 15-40 cols)
-  Responsive text truncation: content lines exceeding available width (terminal - logo - gap) are truncated with `...`, preserving ANSI codes

### Extension API (separate from plugin system)

-  Created `api/crates/extension-api/` — standalone crate for extension protocol types (`xfetch-extension-api`)
-  Added `ConfigProviderRequest` / `ConfigProviderResponse` with its own `ExtensionKind` enum and `KIND_CONFIG_PROVIDER` constant
-  Added `ConfigProviderConfig` struct + `config_providers[]` field to `Config` — runs after theme merge, in declaration order
-  Created `xfetch/src/extensions/` module with `runner.rs` — invokes extension binaries via stdin/stdout JSON protocol, completely decoupled from `plugins/`
-  Extension binaries searched in `~/.config/xfetch/extensions/` (fallback to `plugins/`), prefixed `xfetch-extension-*`
-  Renamed `ConfigProviderConfig.plugin` → `ConfigProviderConfig.extension` to match the concept
-  Switched `xfetch-extension-api` dependency from local path to git remote (`github.com/xfetch-cli/api`)
-  Added `xfetch extension install/list/remove` commands (mirrors plugin commands, installs to `~/.config/xfetch/extensions/`)

### Extensions Built

-  Created sample extension `layout-override` that rewrites `layout` / `modules` at load time
-  Created `config-roulette` extension — reads a JSON list of config file paths, picks one (random or daily strategy), loads the full config file, and returns it; supports 300+ routes from the test suite
-  Created `extensions/` repo skeleton with workspace, .gitignore, and README matching plugins repo style
-  Each extension includes a detailed README with usage, args table, and protocol reference

### Logo & Config Packs

-  Created `tests/` directory with 150 new configs (100 with logos, 50 without) at `~/.config/xfetch/tests/`
-  Replaced all 63 ASCII logos with high-quality art from asciiart.eu (artists: Joan G. Stark, Felix Lee, Shanaka Dias, Hayley Jane Wakenshaw, etc.)
-  Generated `test-commands.md` with 300 test commands for all configs
-  Created 12 city-themed color themes (x, madrid, lahabana, miami, paris, tokio, oslo, helsinki, berlin, london, praha, bogota)
-  Installed all 10 plugins (animate-logo, display-resolution, docker, github-stats, music-player, theme-detection, theme-manager, timezone, user-info, weather)

## 2026-07-24 — v0.2.0

### Theme System (Breaking Change)

-  Fixed merge order: theme now takes highest priority (defaults → config → theme)
-  deep_merge no longer overwrites non-empty strings with empty strings
-  Created berlin.jsonc as a proper monochromatic theme
-  Created THEMES.md with full theme system reference
-  Updated web docs (EN, ES, DE) with corrected merge order and migration guide

### Plugin Documentation

-  Created individual plugin reference pages under web/docs/{en,es,de}/plugins/
-  Streamlined xfetch/docs/PLUGINS.md to redirect to external plugin repository

### Roadmap

-  Closed items removed from scope (module scripting, conditional modules, theme variables)
-  Marked completed: linting (clippy), rustfmt, cross-platform tests, code coverage

### Version

-  Bumped to v0.2.0

## 2026-07-23

## Phase 0 · Foundation & Core

- Initialize Rust project with dependencies
- Cross-platform OS detection (Linux, Windows, macOS)
- System information gathering module
- Configuration system with JSONC support
- UI rendering engine with crossterm

## Phase 1 · System Information Modules

- OS name & architecture display
- Kernel version detection
- Hostname resolution
- Shell detection and display
- Terminal emulator detection
- CPU model & frequency information
- GPU detection (discrete & integrated)
- Memory and RAM usage display
- Disk usage statistics
- Battery status and percentage
- System uptime calculation
- Package count for multiple managers (pacman, dpkg, scoop)
- Desktop environment / window manager detection

## Phase 2 · Visual Customization & Layouts

- Custom ASCII art support from text files
- Image/SVG logo support via viuer
- ANSI color codes in ASCII logos
- Icon customization per module (Nerd Fonts)
- Color customization per module
- Default layout (side-by-side)
- Pac-Man layout with custom header/footer
- Side-block layout
- Tree layout for hierarchical display
- Section layout for grouped information
- Color palette display with style options

## Phase 3 · Documentation & Examples

- Installation guide
- Configuration guide
- Quick install script for Linux/macOS
- PowerShell install script for Windows
- 20+ example configurations
- Sample logos (text and SVG)
- Uninstallation scripts
- Layout documentation

## Phase 4 · Package Manager Expansion

- RPM package manager support (Fedora, RHEL)
- APK package manager support (Alpine)
- Nix package manager support
- Homebrew package manager support (macOS/Linux)
- Chocolatey package manager support (Windows)
- Multiple installed package manager detection
- Package count detection performance optimization

## Phase 5 · Network & Connectivity

- Local IP address detection
- Public IP address fetching (with privacy option)
- IPv6 support
- Network interface information display
- Option to disable IP fetching for privacy

## Phase 6 · Enhanced Modules

- Music player integration (MPD support)
- Spotify current track display
- Weather module with location API
- Timezone and world clock display
- User info and login status
- Display resolution and refresh rate
- Theme and color scheme detection

## Phase 7 · Additional Layouts

- Compact layout for minimal output
- Horizontal layout variant
- Bottom layout with logo below info
- Minimal layout (text-only)
- Layout preview documentation

## Phase 8 · Performance Optimization

- Parallelized slow hardware probes
- Module data caching
- GPU detection optimization for multi-GPU systems
- Lazy loading for optional modules
- Benchmarked and profiled performance
- Modularized file structure

## Phase 9 · CI/CD & Distribution

- GitHub Actions for automated builds
- Binary releases for Linux x86_64, macOS (Intel & ARM), and Windows
- AUR package for Arch Linux
- Homebrew tap for macOS
- Install scripts covering all platforms (Linux, macOS, Windows)
- Automated Rust installation in install.ps1 for Windows

## Phase 10 · Community & Ecosystem

- Themes repository and registry
- Theme download manager (plugin)
- Online theme preview tool
- Community theme contributions process
- Plugin system for custom modules
- Community issue templates for xfetch, plugins, configs, and api
- Contribution guidelines

## Phase 11 · Testing & Quality Assurance

- Unit tests for info module
- Unit tests for config module
- Integration tests for layouts
- 41 tests total, all passing

## Phase 12 · Advanced Features

> Out of respect for the privacy of our users: we have decided to eliminate even the possibility, we maintain this as a record of what should not be done under any circumstances in the future.

## Phase 13 · Documentation & Marketing

- Comprehensive user manual
- Project website with showcase
- Developer documentation
