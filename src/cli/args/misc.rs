use clap::{Subcommand, ValueEnum};

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SchemaKind {
    Fetch,
    Backup,
    Addon,
    Update,
    Doctor,
    Config,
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
