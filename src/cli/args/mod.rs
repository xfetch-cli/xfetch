mod addons;
mod config;
mod misc;
mod parse;
mod root;

pub use addons::{AddonCommands, AddonKindArg};
pub use config::ConfigCommands;
pub use misc::{LogoCommands, SchemaKind, ThemeCommands};
pub use parse::parse_args;
pub use root::{
    AddonFamilyCommands, CatalogCommands, Cli, ColorChoice, Commands, LogLevel, OperationCommands,
    PackageCommands,
};

#[cfg(test)]
mod tests;
