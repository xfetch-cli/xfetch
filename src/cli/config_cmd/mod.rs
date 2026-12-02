use crate::cli::args::{Cli, ConfigCommands};
use crate::config::{ConfigOverrides, default_config_path};
use crate::error::XFetchError;
use std::path::PathBuf;

mod edit;
mod print;
mod text;
mod validate;
mod value;

#[cfg(test)]
pub(crate) use serde_json::Value;
#[cfg(test)]
pub(crate) use text::{lookup, set_top_level_string};

pub fn run(
    action: ConfigCommands,
    cli: &Cli,
    overrides: &ConfigOverrides,
    config_path: Option<String>,
) -> Result<(), XFetchError> {
    let path = config_path
        .clone()
        .map(PathBuf::from)
        .unwrap_or_else(default_config_path);

    match action {
        ConfigCommands::Validate => validate::validate(&path, cli, config_path.is_some()),
        ConfigCommands::Print { raw } => {
            print::print_config(&path, raw, cli, overrides, config_path.clone())
        }
        ConfigCommands::Get { key } => value::get_value(&path, &key, cli, overrides, config_path),
        ConfigCommands::Set { key, value } => value::set_value(&path, &key, &value, cli),
        ConfigCommands::Unset { key } => value::unset_value(&path, &key, cli),
        ConfigCommands::Reset { yes } => edit::reset_config(&path, yes, cli),
        ConfigCommands::Edit => edit::edit_config(&path, cli),
        ConfigCommands::Backups => crate::cli::backup_cmd::list_backups(cli.json),
        ConfigCommands::Prune { keep, dry_run } => {
            crate::cli::backup_cmd::prune(keep, dry_run, cli.json)
        }
        ConfigCommands::Backup {
            output,
            with_addons,
            compress,
            encrypt,
            passphrase_file,
        } => crate::cli::backup_cmd::backup(
            config_path,
            output,
            with_addons,
            compress,
            encrypt,
            passphrase_file,
            cli.json,
        ),
        ConfigCommands::Restore {
            from,
            dry_run,
            root,
            allow_external_paths,
            passphrase_file,
        } => crate::cli::backup_restore::restore(
            config_path,
            from,
            dry_run,
            root,
            allow_external_paths,
            passphrase_file,
            cli.json,
        ),
    }
}

#[cfg(test)]
mod tests;
