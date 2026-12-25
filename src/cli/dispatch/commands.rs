use crate::cli::args::{Cli, Commands};
use crate::cli::{Context, fetch, layer_cmd};
use crate::error::XFetchError;

use super::{addon_family, catalog, operations, packages};

pub(super) fn run(cli: &mut Cli, ctx: &Context, json: bool) -> Result<(), XFetchError> {
    let command = cli.command.take();
    let cli = &*cli;
    match command {
        Some(Commands::Addons(group)) => addon_family::run(group, cli, ctx),
        Some(Commands::Catalog(group)) => catalog::run(group, cli, ctx),
        Some(Commands::Packages(group)) => packages::run(group, cli, ctx),
        Some(Commands::Operations(group)) => operations::run(group, cli, ctx, json),
        Some(Commands::External(argv)) => layer_cmd::run(&argv, cli, ctx),
        None => fetch::run(cli, ctx),
    }
}
