mod install;
mod manage;
mod source;
mod update;

use crate::addons::model::AddonKind;
use crate::cli::args::{AddonCommands, Cli};
use crate::config::{ConfigOverrides, load_config_with_overrides};
use crate::error::XFetchError;

pub fn run(
    kind: AddonKind,
    action: AddonCommands,
    cli: &Cli,
    overrides: &ConfigOverrides,
    config_path: Option<String>,
) -> Result<(), XFetchError> {
    let config = || load_config_with_overrides(config_path.clone(), overrides);

    match action {
        AddonCommands::Install {
            path,
            repo,
            sha256,
            name,
            manifest,
            all,
            force,
            prebuilt,
            source,
            sequential,
        } => install::install_addon(
            kind,
            install::AddonInstallRequest {
                path,
                repo,
                sha256,
                name,
                manifest,
                all,
                force,
                prebuilt,
                source,
                sequential,
            },
            cli.json,
        ),
        AddonCommands::Update {
            name,
            all,
            check,
            force,
            prebuilt,
            source,
        } => {
            let options = crate::addons::update::UpdateOptions {
                all,
                check,
                force,
                source,
                prebuilt,
            };
            update::update_addon(kind, name, options, cli.json)
        }
        AddonCommands::Rollback { name } => update::rollback(kind, &name, cli.json),
        AddonCommands::List { verbose } => manage::list(kind, verbose, cli.json, &config),
        AddonCommands::Info { name } => manage::info(kind, &name, cli.json, &config),
        AddonCommands::Search { query } => manage::search(kind, query.as_deref(), cli.json),
        AddonCommands::Remove { name } => manage::remove(kind, &name, cli.json),
    }
}

#[cfg(test)]
mod tests;
