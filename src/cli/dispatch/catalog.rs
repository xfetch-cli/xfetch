use crate::cli::args::{CatalogCommands, Cli};
use crate::cli::{Context, logo_cmd, theme_cmd};
use crate::error::XFetchError;

pub(super) fn run(group: CatalogCommands, cli: &Cli, ctx: &Context) -> Result<(), XFetchError> {
    match group {
        CatalogCommands::Theme { action } => theme_cmd::run(action, cli, ctx),
        CatalogCommands::Logo { action } => logo_cmd::run(action, cli.json),
    }
}
