# 03 Build and release

This chapter documents how the core binary is built, tested, and released:
package and toolchain inputs, Cargo features, local scripts, GitHub Actions
gates, the release matrix, installers, and generated attributions. Task steps
for users live in [../guides/INSTALLATION.md](../guides/INSTALLATION.md) and
[../guides/UNINSTALLATION.md](../guides/UNINSTALLATION.md).

## Package and toolchain

- Package `xfetch-cli` builds the binary `xfetch` from `src/main.rs`.
- Edition 2024, MSRV `rust-version = "1.98.0"`, license GPL-3.0-only.
- `rust-toolchain.toml` selects `stable` with the `rustfmt` and `clippy`
  components.
- CI checks the MSRV with `cargo +1.98.0 check --locked --all-targets`.
  Release builds pin Rust 1.98.1. Local development can use stable, but code
  must compile on 1.98.0.
- `Cargo.toml` defines no custom `[profile.*]` tables, so release builds use
  Cargo's default release profile.

### API dependency

`Cargo.toml` depends on four crates from the sibling `xfetch-cli/api` checkout
through path plus published-version requirements:

| Crate | Path | Version |
| --- | --- | --- |
| `xfetch-plugin-api` | `../api/crates/plugin-api` | 0.3.3 |
| `xfetch-extension-api` | `../api/crates/extension-api` | 0.3.3 |
| `xfetch-effect-api` | `../api/crates/effect-api` | 0.3.3 |
| `xfetch-layer-api` | `../api/crates/layer-api` | 0.3.3 |

The expected checkout layout is:

```text
xfetch-cli/
├── api/
└── xfetch/
```

A standalone clone cannot build until `../api` is checked out. CI, the release
workflows, the audit workflow, and `install.sh` all fetch the pinned commit
`83ed863cd3c8bce79c2a5a94022959be24bb6abb` (xfetch-api 0.3.3). Bump that ref
together with the API crate versions in `Cargo.toml`. `install.sh` accepts
`XFETCH_API_REF` to override it for local testing. `.cargo/config.toml` sets
`[net] git-fetch-with-cli = true`.

`Cargo.lock` is committed and commands in CI use `--locked`.

## Features and runtime layers

`Cargo.toml` declares one optional feature, enabled by default:

```toml
[features]
default = ["update"]
update = ["dep:tar", "dep:zip", "dep:self-replace"]
```

- `src/main.rs` gates `mod update` behind `#[cfg(feature = "update")]`.
- `src/cli/update_cmd/mod.rs` selects a working updater with the feature and an
  `unavailable` stub without it. `cargo test --locked --no-default-features`
  covers that build.
- Target-specific optional dependencies: `tar` only on Unix; `zip` and
  `self-replace` only on Windows. `windows-sys` is Windows-only and supports
  the native probes under `src/info/platform/windows/`.
- `xfetch build-info` reports the `update`, `encryption`, and `color` flags;
  its text output prints `guest runtime: layer-provided`.

Guest runtime layers are not Cargo features. The core contains only the
generic `src/addons/runtime/` seam (provider discovery, `xfetch-runtime/1`
protocol, provider operations). The WebAssembly engine, WIT, manifests,
policy, and `wasm` tooling live in `xfetch-layers/wasm` and are installed on
demand with `xfetch install wasm` or `xfetch layer install wasm`. Core release
archives contain the `xfetch` binary plus `LICENSE` and `README.md`; no layer
binary is bundled.

For new optional code, keep `cargo check --no-default-features` working, per
the feature rule in
[01 Architecture](01-architecture.md#architectural-constitution).

## Local scripts

| Script | Purpose |
| --- | --- |
| `scripts/ci.sh` | Local CI on Linux/macOS: `cargo fmt --all --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` |
| `scripts/ci.ps1` | Same three checks in PowerShell for Windows |
| `scripts/bench-windows.ps1` | Windows benchmark flow (xfetch vs fastfetch, per-probe latency, fetch tools, footprint); prints Markdown and can save it with `-OutFile` |
| `scripts/bench-linux.sh` | Linux benchmark flow (xfetch vs fastfetch, per-probe latency, fetch tools, footprint); needs a C compiler for the timing/RSS harness and fastfetch; prints Markdown and can save it with `--out` |
| `scripts/ci-windows.sh` | Cross-target `cargo check` and `cargo clippy` for `x86_64-pc-windows-gnu` from Linux/macOS; requires `rustup target add x86_64-pc-windows-gnu`. Check/clippy only: they do not link, and tests need a Windows host |
| `scripts/test-cli-sandbox.sh` | Manual end-to-end check against a release binary in an isolated temporary `HOME`/`XDG` sandbox; not part of `cargo test` |
| `scripts/generate_attributions.py` | Regenerates the dependency attribution table; see below |
| `.github/scripts/sync_roadmap.py` | Syncs `ROADMAP.md` with GitHub issues for the manual roadmap workflow |

`scripts/ci.sh` does not run `cargo audit`, `--no-default-features`, the MSRV
check, or the sandbox script. Run those separately (see
[04 Development](04-development.md#local-verification-commands)).

## CI workflows

| Workflow | Triggers | Purpose |
| --- | --- | --- |
| `.github/workflows/rust-tests.yml` | Push to `main`, pull requests, manual | Format, clippy, tests, MSRV, coverage |
| `.github/workflows/security-audit.yml` | Push to `main`, pull requests, Mondays at 06:17 UTC | `cargo audit --deny warnings` |
| `.github/workflows/release.yml` | Tag push `v*`, manual tag input | Release gate, target builds, checksums, signing, GitHub release |
| `.github/workflows/auto-release.yml` | Push to `main`, manual | Tag the `Cargo.toml` version and dispatch `release.yml` |
| `.github/workflows/roadmap-sync.yml` | Manual only | Sync `ROADMAP.md` with issues |

All Rust workflows check out `../api` at the pinned `API_REF` and pin GitHub
Actions by commit SHA.

### Test workflow jobs

- **Linux (`test`):** `cargo fmt --all --check`,
  `cargo clippy --all-targets -- -D warnings`, `cargo test --locked`.
- **macOS Intel (`macos-tests`, `macos-15-intel`) and macOS ARM64
  (`macos-arm64-tests`, `macos-latest`):** clippy and `cargo test --locked`.
- **Windows (`windows-tests`):** updater tests with
  `cargo test --locked --no-default-features --features update --bin xfetch update::`,
  then `cargo test --locked`, then clippy.
- **MSRV (`msrv`):** installs Rust 1.98.0 with a minimal profile and runs
  `cargo +1.98.0 check --locked --all-targets`.
- **Coverage (`coverage`):** installs `cargo-llvm-cov` 0.9.2 and runs
  `cargo llvm-cov --locked --lcov --output-path lcov.info`, uploading the LCOV
  file as an artifact. No coverage threshold is enforced.

### Gates summary

- **Format:** `cargo fmt --all --check` (Linux test job and local scripts).
- **Lint:** `cargo clippy --all-targets -- -D warnings` on Linux, macOS, and
  Windows.
- **Tests:** `cargo test --locked` on Linux, macOS (x86_64 and arm64), and
  Windows.
- **No default features:** local `cargo test --locked --no-default-features`;
  CI runs the Windows updater subset without default features.
- **MSRV:** `cargo +1.98.0 check --locked --all-targets`.
- **Audit:** `cargo audit --deny warnings` with `cargo-audit` 0.22.2 on pull
  requests, pushes to `main`, weekly, and in the release gate.
- **Coverage:** LCOV artifact, informational.
- **Docs:** no automated docs build, link check, or drift check is configured
  (tracked as a risk in
  [05 Candidates and boundaries](05-candidates-and-boundaries.md#prioritized-risks)).

## Release process

1. **Version bump.** Update the `xfetch-cli` version in `Cargo.toml` and
   `Cargo.lock`. `auto-release.yml` reads the version from `Cargo.toml`,
   validates the semver shape, verifies `Cargo.lock` has the same `xfetch-cli`
   version, creates the tag `v<version>` at the pushed commit if it does not
   exist, and dispatches `release.yml` on `main` with that tag.
2. **Release gate (`release.yml`).** Before any build, the gate fails unless:
   - every core API dependency version in `Cargo.toml` matches
     `../api/crates/<crate>/Cargo.toml`, and that exact version is already
     published on crates.io (so `cargo install xfetch-cli` can resolve it);
   - the tagged commit is an ancestor of `origin/main`;
   - the tag version matches `Cargo.toml`;
   - `cargo test --locked` passes with Rust 1.98.1;
   - `cargo audit --deny warnings` passes with `cargo-audit` 0.22.2.
3. **Build matrix.** Each target builds with
   `cargo +1.98.1 build --release --locked --target <target>`.

   | Target | Runner | Archive |
   | --- | --- | --- |
   | `x86_64-unknown-linux-gnu` | `ubuntu-22.04` | `.tar.gz` |
   | `aarch64-unknown-linux-gnu` | `ubuntu-24.04-arm` | `.tar.gz` |
   | `x86_64-unknown-linux-musl` | `ubuntu-latest` | `.tar.gz` |
   | `x86_64-apple-darwin` | `macos-15-intel` | `.tar.gz` |
   | `aarch64-apple-darwin` | `macos-latest` | `.tar.gz` |
   | `x86_64-pc-windows-msvc` | `windows-latest` | `.zip` |

   The musl build installs `musl-tools`. Each archive stages the binary
   (`xfetch` or `xfetch.exe`), `LICENSE`, and `README.md`; Unix uses
   `tar -czf`, Windows uses the runner's 7-Zip because Git Bash `tar` cannot
   write zip archives.
4. **Checksums.** The `checksums` job validates that every archive contains
   the expected binary and writes `SHA256SUMS`.
5. **Signing and provenance.** The `sign` job signs `SHA256SUMS` with cosign
   keyless OIDC (`SHA256SUMS.bundle`) and creates build provenance attestations
   for all archives.
6. **Publish.** The `release` job runs in the `release` environment, verifies
   the cosign certificate identity and issuer, verifies `sha256sum -c
   SHA256SUMS`, and publishes a GitHub release with the archives,
   `SHA256SUMS`, and `SHA256SUMS.bundle`. Required reviewers for the `release`
   environment are a repository setting; YAML cannot enforce them.

The workflow publishes GitHub release artifacts. It does not run `cargo
publish`; the gate instead verifies that the API crates for the pinned
versions are already on crates.io.

## Installers

- `install.sh` builds from source on Linux and macOS: detects OS, architecture,
  distribution, and Android/Termux/proot-distro environments; installs missing
  system dependencies only after confirmation (`--install-deps` or `--yes`
  pre-authorizes non-interactive runs; sudo is used only for that step);
  installs Rust via rustup if cargo/rustc is missing or older than 1.98;
  ensures `../api` at `API_REF`; runs
  `CARGO_NET_GIT_FETCH_WITH_CLI=true cargo build --release --locked`; installs
  the binary under `${PREFIX:-$HOME/.local}/bin`; generates a starter config
  with `xfetch --gen-config` when none exists; updates shell rc files
  idempotently; verifies `xfetch --version`; prints a summary. `--local`
  installs from the current checkout; other flags cover prefix, bin/config
  dirs, PATH, config skip, and skipping the build (`--no-cargo-install`).
- `install.ps1` is the Windows source installer; it checks out `../api` and
  runs `cargo install --locked --path .`. `install-prebuilt.sh` and
  `install-prebuilt.ps1` download release archives. The prebuilt installers
  fetch and verify `SHA256SUMS`; from v1.0.1 onward a missing
  `SHA256SUMS.bundle` aborts unless explicitly overridden, and the bundle is
  verified with cosign when cosign is available (`--require-signature` /
  `-RequireSignature` makes it mandatory).
- `uninstall.sh` and `uninstall.ps1` remove installed files; `xfetch
  self-uninstall` removes the binary and optionally config, cache, and data
  (`src/cli/uninstall_cmd/`).

`install.sh` still carries Android-era flags from the Wasm-in-core period; see
[05 Candidates and boundaries](05-candidates-and-boundaries.md#known-debt-to-pay-down).

## Attributions regeneration

`scripts/generate_attributions.py` is a local maintenance helper, not part of
the build:

```bash
python3 scripts/generate_attributions.py
```

It runs `cargo metadata --format-version 1 --locked`, walks the runtime
dependencies of the default feature set across supported platforms (skipping
dev and build dependencies), and writes a sorted table with crate, version,
license, direct yes/no, and repository or crates.io link. It also emits license
notes for crates licensed only under LGPL (no ` OR ` alternative).

The generated file is written directly to
[../guides/ATTRIBUTIONS.md](../guides/ATTRIBUTIONS.md); its header states the
regeneration command. The Spanish mirror lives at
[../../es/guides/ATTRIBUTIONS.md](../../es/guides/ATTRIBUTIONS.md).

When dependencies change, update `Cargo.lock`, regenerate the attributions
table, and run the audit gate.

## Documentation structure

There is no static-site generator or docs build job: documentation is plain
Markdown under `docs/` rendered from the repository, and the only generated
document is the attributions table.

- [`docs/README.md`](../../README.md) indexes both languages.
- [`docs/en/structure.md`](../structure.md) is the English map; its chapters
  live in `docs/en/structure/`.
- `docs/en/guides/` holds the 16 user and author guides.
- `docs/es/` mirrors the map, chapters, and guides.

The target layout and rules are defined in
[01 Architecture](01-architecture.md#documentation-layout-target); the current
files and audiences are mapped in
[02 Code layout](02-code-layout.md#documentation-layout).

## Related documents

- [../guides/INSTALLATION.md](../guides/INSTALLATION.md)
- [../guides/UNINSTALLATION.md](../guides/UNINSTALLATION.md)
- [../guides/ATTRIBUTIONS.md](../guides/ATTRIBUTIONS.md)
- [docs/README.md](../../README.md)
- [../structure.md](../structure.md)
