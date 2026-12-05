use clap::{Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Subcommand, Debug)]
pub enum InventoryAction {
    /// Emit an OpenSSH signature for an inventory report.
    Sign {
        report: PathBuf,
        /// OpenSSH signing key.
        #[arg(long)]
        key: PathBuf,
    },
    /// Verify a signed inventory report against a local trust file.
    Verify {
        report: PathBuf,
        #[arg(long)]
        signature: PathBuf,
        #[arg(long)]
        allowed_signers: PathBuf,
        #[arg(long)]
        identity: String,
    },
    /// Compare two inventory reports after verifying both signatures.
    Compare {
        before: PathBuf,
        after: PathBuf,
        #[arg(long)]
        before_signature: PathBuf,
        #[arg(long)]
        after_signature: PathBuf,
        #[arg(long)]
        allowed_signers: PathBuf,
        #[arg(long)]
        identity: String,
    },
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SchemaKind {
    Fetch,
    Backup,
    Addon,
    Update,
    Doctor,
    Config,
    Inventory,
    #[default]
    All,
}

#[derive(Subcommand, Debug)]
pub enum ThemeCommands {
    /// List installed themes.
    List,
    /// Search the remote theme registry.
    Search { query: Option<String> },
    /// Show metadata for one remote theme.
    Info { name: String },
    /// Install a theme from the remote registry.
    Install {
        name: String,
        /// Reinstall an already installed theme.
        #[arg(long)]
        force: bool,
    },
    /// Update installed themes from the remote registry.
    Update {
        name: Option<String>,
        /// Update every installed theme present in the registry.
        #[arg(long)]
        all: bool,
        /// Only report; exit 1 when an update is available.
        #[arg(long)]
        check: bool,
        /// Reinstall even when the registry version is not newer.
        #[arg(long)]
        force: bool,
    },
    /// Set the active theme in the config.
    Set { name: String },
    /// Remove an installed theme.
    Remove { name: String },
    /// Export the current visual config as a reusable theme.
    Export { name: String },
}

#[derive(Subcommand, Debug)]
pub enum LogoCommands {
    /// List logos from the remote catalog.
    List { query: Option<String> },
    /// Print one logo from the remote catalog.
    Preview { name: String },
}

#[derive(Subcommand, Debug)]
pub enum WasmCommands {
    /// Print the resolved kind, manifest, capabilities and limits of an
    /// artifact without executing it.
    Inspect { path: String },
    /// Execute a wasm guest with a raw JSON request and print its response.
    /// Useful for authors and for scripted end-to-end checks.
    Run {
        path: String,
        /// JSON request passed to the guest (defaults to `{}`).
        #[arg(long)]
        request: Option<String>,
        /// Read the JSON request from a file instead of `--request`.
        #[arg(long, value_name = "PATH")]
        request_file: Option<String>,
        /// Safety timeout in seconds; overrides the manifest limit.
        #[arg(long)]
        timeout: Option<u64>,
        /// Guest contract used to select the component world.
        #[arg(long, value_parser = ["plugin", "effect", "extension", "command"], default_value = "plugin")]
        kind: String,
    },
    /// Print the WIT package for component guests (componentize-py,
    /// componentize-js, wit-bindgen, ...).
    Wit,
}
