use clap::Subcommand;

use crate::cli::args::addons::{AddonCommands, AddonKindArg};

#[derive(Subcommand, Debug)]
pub enum PackageCommands {
    /// Manage intro effects.
    #[command(alias = "effect")]
    Effects {
        #[command(subcommand)]
        action: AddonCommands,
    },
    /// Manage any addon kind with one command family.
    Addon {
        #[arg(value_enum)]
        kind: AddonKindArg,
        #[command(subcommand)]
        action: AddonCommands,
    },
    /// Install an optional runtime layer (for example `wasm`).
    Install {
        /// Layer/runtime name or source.
        name: String,
    },
}
