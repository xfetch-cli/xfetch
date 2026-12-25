# 04 Development

This chapter is the working checklist for changing the core: where code goes,
how to add a module, a CLI command, or a guest runtime layer, which tests and
docs are required, which commands to run before claiming completion, and how
to prepare a pull request.

## Before you start

- Check out `xfetch-cli/api` next to `xfetch-cli/xfetch` at the pinned
  `API_REF` (see [03 Build and release](03-build-and-release.md#api-dependency)).
  The crate does not build without `../api`.
- Use a Rust toolchain that satisfies MSRV 1.98.0 (edition 2024). CI's MSRV job
  uses 1.98.0; release builds use 1.98.1.
- Branch from the latest `dev` and open pull requests against `dev`; `main` is
  the release branch (see [Commit and PR hygiene](#commit-and-pr-hygiene)).

## Adding code checklist

- Follow the [Target Structure Model](01-architecture.md#target-structure-model):
  place new behavior in the owning capability folder; when a file crosses 100
  lines of logic or mixes workflows, turn it into a same-named folder with a
  `mod.rs` facade and responsibility-focused children, recursing at any depth
  when a child grows.
- Re-export only the narrow crate-internal surface callers need.
- Add unit tests beside the module and CLI integration tests for user-visible
  contracts. Guest and layer integration tests belong in the runtime layer
  repository.
- Keep platform `cfg` at platform edges.
- Do not add dependencies from lower layers to `cli`/`ui` and do not duplicate
  addon lifecycle logic. Route guest artifacts through
  `src/addons/runtime/`; never link a concrete guest engine back into the core.
- Update the English documentation and the Spanish mirror when contracts or
  structure change: structure chapters for rule, layout, build, and debt
  changes; guides for user-facing commands, flags, and config keys; help
  snapshots for CLI output; `CHANGELOG.md` for user-visible release changes.
- Run the full verification gate before claiming completion.

## Adding a module

1. Choose the owning capability folder under `src/` (`config`, `info`, `ui`,
   `addons`, `cli`, ...). Name the file or folder after the responsibility,
   not a generic bucket.
2. If the file has more than 100 lines of logic or mixes workflows, create a
   same-named folder with a thin `mod.rs` facade and split children by
   responsibility. Repeat recursively when a child grows.
3. Wire it from the parent `mod.rs`: declare the submodule and re-export only
   what callers need. Default to private; use `pub(super)` for parent/sibling
   helpers and `pub(crate)` for the internal API.
4. Keep dependency direction inward: lower layers (`config`, `info`, `addons`,
   `update`) must not depend on `cli`, `cli::tui`, or presentation helpers.
5. Put unit tests beside the module (`tests.rs` or `tests/`) and keep platform
   specifics at platform edges.
6. If the module changes the documented layout, update
   [02 Code layout](02-code-layout.md); if it adds or moves a capability
   boundary, update
   [05 Candidates and boundaries](05-candidates-and-boundaries.md).

## Adding a CLI command

1. Add the clap definition under `src/cli/args/`: root command groups live in
   `args/root/commands/{addons,catalog,operations,packages}.rs`; shared parsing
   and help normalization live in `args/parse/`.
2. Dispatch it from `src/cli/dispatch/`: `commands.rs` routes the top-level
   command groups and the external-subcommand layer hook; early flags,
   maintenance flags, and the default fetch have their own dispatch files.
3. Put the handler in `src/cli/<command>/` and compose lower layers from it.
   Map errors to `XFetchError` with the stable exit codes in `src/error.rs`;
   never call `process::exit` outside `exit_on_error`.
4. For JSON output, use `src/cli/output/` with `JSON_SCHEMA_VERSION` and keep
   machine-readable payloads on stdout and logs/progress on stderr. Update
   `src/cli/schema_cmd/` when a documented machine-readable output changes.
5. Update `tests/help_snapshots.rs` and `tests/snapshots/` for help or
   deterministic output changes. Help output is ASCII-only and must not contain
   emojis (enforced by the snapshot test).
6. Update the owning guide in `docs/en/guides/CLI.md` (plus the Spanish mirror)
   and any config guide whose keys change. Update the module map in
   [02 Code layout](02-code-layout.md) if you added a new command module.

## Adding a guest runtime layer

Guest runtimes are external layers. The core must stay agnostic of concrete
guest formats; the example layer is `xfetch-layers/wasm`.

1. **Keep the core generic.** Do not add an engine crate or dependency to
   `Cargo.toml`, do not add a `wasm`-style Cargo feature, and do not add
   format-specific logic to `src/`. The only core surface is
   `src/addons/runtime/`: provider discovery under `provider/`, the
   `xfetch-runtime/1` envelope under `protocol/`, and the operations under
   `operations/` (`detect`, `describe`, `execute`, `name`, `install/`,
   `prebuilt/`).
2. **Create the layer repository.** One layer is one repository, one manifest,
   and one top-level command (`xfetch <name> ...`) in the `xfetch-layers`
   organization. The layer owns its engine, policy, tooling, CI, releases, and
   docs.
3. **Declare the provider in the layer manifest.** A layer manifest with a
   `guest_runtime` block advertises the runtime, for example the wasm layer:

   ```json
   {
     "manifest_version": 1,
     "name": "wasm",
     "kind": "layer",
     "runtime": "native",
     "entry": "run",
     "guest_runtime": {
       "id": "wasm",
       "protocol": 1,
       "extensions": ["wasm"],
       "magic_hex": "0061736d"
     }
   }
   ```

   The core's provider registry (`src/addons/runtime/provider/`) reads
   installed layer manifests, matches `guest_runtime` blocks, and ignores
   malformed or incompatible protocol versions.
4. **Implement the provider protocol.** The layer's provider binary speaks JSON
   lines over stdin/stdout. Requests carry `protocol: "xfetch-runtime/1"`, an
   `operation`, and `args`; responses are one JSON object with `protocol`,
   `ok`, and `result` or `error`. Core operations map to `detect`, `describe`,
   `execute`, `install_file`, `download_install`, `install_source`,
   `name_from_path`, `prebuilt_resolve`, and `prebuilt_install`. Guest
   artifacts are recognized by the manifest's magic prefix or extension, never
   by a hardcoded core rule.
5. **Route families through the seam.** `plugins`, `effects`, `extensions`,
   `commands`, `layers`, `addons/install/`, `addons/prebuilt/`, and
   `install_support/source.rs` must call `crate::addons::runtime` rather than
   branching on a concrete runtime. Receipts record the runtime reported by the
   provider and keep historical `.wasm` naming compatibility.
6. **Install and discover the layer.** `xfetch install <name>` is an alias for
   `xfetch layer install <name>` (`src/cli/dispatch/packages.rs`); installation
   reuses the shared catalog, prebuilt, receipt, and update infrastructure in
   `src/addons/`. Add the layer route to the `xfetch-layers/catalog` repository
   outside this repo. Without the layer installed, native addons keep working
   and guest artifact operations fail with an actionable install error.
7. **Test both sides.** Add provider protocol tests under
   `src/addons/runtime/tests/` and end-to-end tests in the layer repository.
   Cover the case with the layer installed and the case without it. Any change
   to the manifest block or envelope protocol bumps the version and updates
   both sides.
8. **Document the boundary.** Update
   [05 Candidates and boundaries](05-candidates-and-boundaries.md#boundaries-core-and-optional-guest-runtime-layers),
   [03 Build and release](03-build-and-release.md#features-and-runtime-layers),
   and the `WASM.md` and `LAYERS.md` guides in English and Spanish. Do not add
   a core release dependency or feature for the layer.

## Tests and documentation rules

### Test rules

- Unit tests live beside the module in `tests.rs` or `tests/`.
- CLI integration tests live in `tests/` (`cli.rs`, `share_mode.rs`,
  `help_snapshots.rs` plus `snapshots/`); they drive the built binary with
  isolated `HOME`/`XDG` directories.
- Help and deterministic output changes require regenerating or updating the
  snapshots in `tests/snapshots/`.
- `scripts/test-cli-sandbox.sh` is a manual release-binary check and is not
  part of `cargo test`.
- A refactor keeps the full gate green; do not mix behavior changes into a
  structure-only refactor.

### Documentation rules

Owner: the maintainer changing behavior or structure owns the matching
documentation update in the same change; reviewers check the relevant row
against the diff.

| Artifact | Level | Primary audience | Freshness trigger |
| --- | --- | --- | --- |
| `src/**` comments and doc comments | L0 | Maintainers reading code | Any edit to the file |
| `docs/en/structure/*.md` | L2/L4 | Maintainers, contributors, reviewers | Change to architecture rules, module layout, CI, dependencies, build/release, or debt/boundaries |
| `docs/en/structure.md` | L2 | Maintainers, contributors | Chapter added, renamed, or removed; guide set changes |
| `docs/en/guides/*.md` | L3 | Users, addon authors, operators | Release or behavior/flag/config-key change |
| `docs/es/**` mirrors | L2/L3 | Spanish readers | Same change as the English source |
| `docs/README.md` | L2 | All readers | Guide or chapter added, renamed, or removed |
| `tests/snapshots/*` | L3 contract snapshot | CLI users, CI | CLI help or deterministic output change |
| `docs/en/guides/ATTRIBUTIONS.md` | L3 reference | License reviewers | `Cargo.lock` or dependency change |

- English is the authoring source. Update the Spanish mirror in the same
  change; Spanish structure chapters live under `es/structure/` and the map is
  `es/estructura.md`.
- One fact, one home. Structure chapters own rules, layout, build/release, and
  debt; guides own task steps, flags, and config keys. Link across, do not copy.
- Code owns behavior, tests own intent, history owns rationale. Do not restate
  code line by line; L0 comments explain invariants and why.
- No Markdown in `src/`. Documentation lives under `docs/`.
- Help output and docs contain no emojis; help output is ASCII-only.
- Generated content (dependency attributions, help snapshots) is regenerated
  from its source, never hand-edited.
- Mark unverified commands or unknowns explicitly; do not smooth them into
  confident prose.
- What is not duplicated here: the full flag reference lives in
  [../guides/CLI.md](../guides/CLI.md) and clap help; config keys live in
  [../guides/CONFIGURATION.md](../guides/CONFIGURATION.md) and the config model;
  per-symbol contracts live in code and doc comments; release history lives in
  `CHANGELOG.md`.

## Local verification commands

Run from the `xfetch` repository root with `../api` checked out:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test --locked
cargo test --locked --no-default-features
cargo audit --deny warnings
bash scripts/ci.sh
```

Notes:

- `cargo audit` requires `cargo-audit` (CI pins 0.22.2).
- `bash scripts/ci.sh` runs `cargo fmt --all --check`, clippy, and
  `cargo test` only. It does not run audit, the no-default-features test, the
  MSRV check, or the sandbox script.
- Windows: `scripts/ci.ps1`. Cross-target from Linux/macOS:
  `bash scripts/ci-windows.sh` after `rustup target add x86_64-pc-windows-gnu`
  (check and clippy only; tests need a Windows host).
- MSRV: `cargo +1.98.0 check --locked --all-targets`.
- Sandbox end-to-end check:
  `cargo build --release --locked && bash scripts/test-cli-sandbox.sh`
  (isolated temporary `HOME`/`XDG`; starts a local Python HTTP server for
  catalog checks when sibling theme/logo repositories exist).
- CI equivalents: `.github/workflows/rust-tests.yml` runs format, clippy,
  tests, MSRV, and coverage; `.github/workflows/security-audit.yml` runs the
  audit. See [03 Build and release](03-build-and-release.md#ci-workflows).

## Commit and PR hygiene

- **Branch model:** `dev` is the integration branch; open every pull request
  against `dev`. `main` is the release branch; maintainers merge `dev` into
  `main` for releases, and feature or fix PRs do not target `main`.
- Start from the latest `dev`:

  ```bash
  git fetch origin
  git checkout dev
  git pull origin dev
  git checkout -b feature/my-change
  ```

- Write code, comments, docs, and commit messages in English.
- Keep changes focused; minimize new dependencies; follow existing style (no
  trailing whitespace, consistent indentation).
- Keep refactors separate from behavior changes when paying down debt.
- Update tests, docs, snapshots, and `CHANGELOG.md` (for user-visible release
  changes) in the same pull request as the code change.
- Run the local verification gate before claiming completion and list the
  commands you ran in the pull request description.
- Help output and documentation stay plain: ASCII help, no emojis, no
  marketing framing.

## Related documents

- [01 Architecture](01-architecture.md)
- [02 Code layout](02-code-layout.md)
- [03 Build and release](03-build-and-release.md)
- [05 Candidates and boundaries](05-candidates-and-boundaries.md)
- [../guides/CLI.md](../guides/CLI.md)
- [../guides/CONFIGURATION.md](../guides/CONFIGURATION.md)
- [../guides/LAYERS.md](../guides/LAYERS.md)
- [../guides/WASM.md](../guides/WASM.md)
- [../../../CONTRIBUTING.md](../../../CONTRIBUTING.md)
