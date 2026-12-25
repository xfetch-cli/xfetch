use crate::cli::args::Cli;
use crate::cli::{backup_cmd, backup_restore, modules, output};
use crate::error::XFetchError;
use crate::runtime;

pub(super) fn handle(cli: &Cli, json: bool) -> Option<Result<(), XFetchError>> {
    if cli.backup {
        return Some(backup_cmd::backup(
            cli.config.clone(),
            None,
            false,
            false,
            false,
            None,
            json,
        ));
    }

    if cli.restore {
        return Some(backup_restore::restore(
            cli.config.clone(),
            None,
            false,
            None,
            false,
            None,
            json,
        ));
    }

    if cli.list_layouts {
        if json {
            return Some(output::print_json(&crate::ui::LAYOUT_NAMES));
        }
        for name in crate::ui::LAYOUT_NAMES {
            println!("{name}");
        }
        return Some(Ok(()));
    }

    if cli.list_modules {
        return Some(modules::print_modules(json));
    }

    if cli.clean_cache {
        return Some(
            crate::cache::clean()
                .map_err(|err| XFetchError::CleanCache(err.to_string()))
                .map(|()| {
                    if json {
                        let _ = output::print_json(&serde_json::json!({"cleaned": true}));
                    } else {
                        runtime::info("Cache cleaned.");
                    }
                }),
        );
    }

    None
}
