use crate::addons::model::AddonKind;
use crate::cli::args::{AddonFamilyCommands, Cli};
use crate::cli::{Context, addon_cmd, run_cmd};
use crate::error::XFetchError;

pub(super) fn run(group: AddonFamilyCommands, cli: &Cli, ctx: &Context) -> Result<(), XFetchError> {
    match group {
        AddonFamilyCommands::Plugin { action } => addon_cmd::run(
            AddonKind::Plugin,
            action,
            cli,
            &ctx.overrides,
            ctx.config_path.clone(),
        ),
        AddonFamilyCommands::Extension { action } => addon_cmd::run(
            AddonKind::Extension,
            action,
            cli,
            &ctx.overrides,
            ctx.config_path.clone(),
        ),
        AddonFamilyCommands::Command { action } => addon_cmd::run(
            AddonKind::Command,
            action,
            cli,
            &ctx.overrides,
            ctx.config_path.clone(),
        ),
        AddonFamilyCommands::Layer { action } => addon_cmd::run(
            AddonKind::Layer,
            action,
            cli,
            &ctx.overrides,
            ctx.config_path.clone(),
        ),
        AddonFamilyCommands::Run { name, render, args } => {
            run_cmd::run(&name, &args, render, cli.json, ctx)
        }
    }
}
