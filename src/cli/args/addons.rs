use clap::{Subcommand, ValueEnum};

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum AddonKindArg {
    Plugin,
    Effect,
    Extension,
    Command,
    Layer,
}

#[derive(Subcommand, Debug)]
pub enum AddonCommands {
    /// Install an addon from a catalog name, local path, repository, wasm file or URL.
    #[command(
        long_about = "Install an addon from a catalog name, local path, repository, wasm file or URL.

For layers, a bare name is resolved through the ordered xfetch-layers routing catalog (dev first). Use --repo to bypass routing. Each installed layer owns its own --help: run 'xfetch <layer> --help'.",
        after_help = "Examples:
  xfetch layer install git-context
  xfetch layer install ./layers/git-context
  xfetch layer install https://example.com/xfetch-layer-demo.wasm --sha256 <64-hex-digest>
  xfetch layer install git-context --repo https://github.com/xfetch-layers/dev.git"
    )]
    Install {
        /// Layer/addon name, local directory, native binary, wasm file or URL.
        #[arg(value_name = "SOURCE")]
        path: Option<String>,
        /// Repository to install from; overrides catalog routing.
        #[arg(long, short)]
        repo: Option<String>,
        /// Expected SHA-256 (hex) of a downloaded wasm artifact.
        #[arg(long, value_name = "HEX")]
        sha256: Option<String>,
        /// Override the installed name for a direct wasm file or URL.
        #[arg(long)]
        name: Option<String>,
        /// Sidecar manifest to attach to a direct wasm file or URL.
        #[arg(long, value_name = "FILE")]
        manifest: Option<String>,
        /// Install every addon available in the routed catalog.
        #[arg(long)]
        all: bool,
        /// Reinstall addons that are already installed (with --all).
        #[arg(long)]
        force: bool,
        /// Download a published prebuilt artifact instead of building from source.
        #[arg(long, conflicts_with = "source")]
        prebuilt: bool,
        /// Build from source even when a prebuilt artifact is available.
        #[arg(long, conflicts_with = "prebuilt")]
        source: bool,
        /// Install --all addons one at a time instead of in parallel.
        #[arg(long)]
        sequential: bool,
    },
    /// Update an installed addon, or every installed addon with --all.
    Update {
        name: Option<String>,
        /// Update every installed addon.
        #[arg(long)]
        all: bool,
        /// Only check; exit with code 1 when an update is available.
        #[arg(long)]
        check: bool,
        /// Reinstall even when the catalog version is not newer.
        #[arg(long)]
        force: bool,
        /// Download the prebuilt artifact even when the receipt says source.
        #[arg(long, conflicts_with = "source")]
        prebuilt: bool,
        /// Rebuild from source instead of downloading a prebuilt artifact.
        #[arg(long, conflicts_with = "prebuilt")]
        source: bool,
    },
    /// Restore the previous artifact saved by the last update.
    Rollback { name: String },
    /// List installed addons.
    List {
        /// Show kind, runtime, version, capabilities and enabled state.
        #[arg(long, short)]
        verbose: bool,
    },
    /// Show one installed addon and its configuration snippet.
    Info { name: String },
    /// Search the remote catalog. Omit the query to list everything.
    #[command(alias = "available")]
    Search { query: Option<String> },
    /// Remove an installed addon.
    Remove { name: String },
}
