use clap::Subcommand;

use crate::cli::args::misc::{LogoCommands, ThemeCommands};

#[derive(Subcommand, Debug)]
pub enum CatalogCommands {
    /// Manage local and remote themes.
    Theme {
        #[command(subcommand)]
        action: ThemeCommands,
    },
    /// Browse and preview the ASCII logo catalog.
    Logo {
        #[command(subcommand)]
        action: LogoCommands,
    },
}
