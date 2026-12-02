use crate::cli::Context;
use crate::cli::args::{Cli, ThemeCommands};
use crate::error::XFetchError;

mod commands;
mod registry;

pub fn run(action: ThemeCommands, cli: &Cli, ctx: &Context) -> Result<(), XFetchError> {
    match action {
        ThemeCommands::List => commands::list(cli),
        ThemeCommands::Search { query } => commands::search(query.as_deref(), cli.json),
        ThemeCommands::Info { name } => commands::info(&name, cli.json),
        ThemeCommands::Install { name, force } => commands::install(&name, force, cli.json),
        ThemeCommands::Update {
            name,
            all,
            check,
            force,
        } => commands::update(name.as_deref(), all, check, force, cli.json),
        ThemeCommands::Set { name } => commands::set(&name, cli, ctx),
        ThemeCommands::Remove { name } => commands::remove(&name, cli),
        ThemeCommands::Export { name } => commands::export(&name, cli, ctx),
    }
}

#[cfg(test)]
pub(crate) use registry::{validate_theme, version_newer};

#[cfg(test)]
mod tests;
