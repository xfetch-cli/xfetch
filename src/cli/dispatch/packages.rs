use crate::addons::model::AddonKind;
use crate::cli::args::{AddonCommands, AddonKindArg, Cli, PackageCommands};
use crate::cli::{Context, addon_cmd};
use crate::error::XFetchError;

pub(super) fn run(group: PackageCommands, cli: &Cli, ctx: &Context) -> Result<(), XFetchError> {
    match group {
        PackageCommands::Effects { action } => addon_cmd::run(
            AddonKind::Effect,
            action,
            cli,
            &ctx.overrides,
            ctx.config_path.clone(),
        ),
        PackageCommands::Addon { kind, action } => addon_cmd::run(
            addon_kind(kind),
            action,
            cli,
            &ctx.overrides,
            ctx.config_path.clone(),
        ),
        PackageCommands::Install { name } => addon_cmd::run(
            AddonKind::Layer,
            AddonCommands::Install {
                path: Some(name),
                repo: None,
                sha256: None,
                name: None,
                manifest: None,
                all: false,
                force: false,
                prebuilt: false,
                source: false,
                sequential: false,
            },
            cli,
            &ctx.overrides,
            ctx.config_path.clone(),
        ),
    }
}

fn addon_kind(kind: AddonKindArg) -> AddonKind {
    match kind {
        AddonKindArg::Plugin => AddonKind::Plugin,
        AddonKindArg::Effect => AddonKind::Effect,
        AddonKindArg::Extension => AddonKind::Extension,
        AddonKindArg::Command => AddonKind::Command,
        AddonKindArg::Layer => AddonKind::Layer,
    }
}
