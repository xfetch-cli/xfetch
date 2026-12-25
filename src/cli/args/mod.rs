mod addons;
mod config;
mod misc;
mod parse;
mod root;

pub use addons::{AddonCommands, AddonKindArg};
pub use config::ConfigCommands;
pub use misc::{LogoCommands, SchemaKind, ThemeCommands, WasmCommands};
pub use parse::parse_args;
pub use root::{Cli, ColorChoice, Commands, LogLevel};

#[cfg(test)]
mod tests;
