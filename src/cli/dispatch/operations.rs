use crate::cli::args::{Cli, OperationCommands};
use crate::cli::{
    Context, build_info_cmd, completions, config_cmd, doctor, env_cmd, modules, paths_cmd,
    schema_cmd, uninstall_cmd, update_cmd,
};
use crate::error::XFetchError;

pub(super) fn run(
    group: OperationCommands,
    cli: &Cli,
    ctx: &Context,
    json: bool,
) -> Result<(), XFetchError> {
    match group {
        OperationCommands::Update {
            check,
            prebuilt,
            bin_dir,
            yes,
            rollback,
        } => update_cmd::run(check, prebuilt, bin_dir, yes, rollback, cli),
        OperationCommands::Doctor {
            network,
            fix,
            bench,
            image,
        } => doctor::run(
            network,
            fix,
            bench,
            image,
            cli.json,
            ctx.config_path.clone(),
            &ctx.overrides,
        ),
        OperationCommands::Modules => modules::print_modules(json),
        OperationCommands::Config { action } => {
            config_cmd::run(action, cli, &ctx.overrides, ctx.config_path.clone())
        }
        OperationCommands::Completions { shell } => completions::completions(shell),
        OperationCommands::Man { output } => completions::man(output),
        OperationCommands::Schema { kind } => schema_cmd::run(kind),
        OperationCommands::Paths => paths_cmd::run(ctx.config_path.clone(), cli.json),
        OperationCommands::Env => env_cmd::run(ctx.config_path.clone(), cli.json),
        OperationCommands::BuildInfo => build_info_cmd::run(cli.json),
        OperationCommands::SelfUninstall { purge, yes } => uninstall_cmd::run(purge, yes, cli.json),
    }
}
