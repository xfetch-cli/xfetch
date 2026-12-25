use crate::cli::args::Cli;
use crate::error::XFetchError;

pub(super) fn validate(cli: &Cli) -> Result<(), XFetchError> {
    if cli.backup && cli.restore {
        return Err(XFetchError::Usage(
            "use either --backup or --restore, not both.".to_string(),
        ));
    }

    if (cli.backup || cli.restore) && cli.command.is_some() {
        return Err(XFetchError::Usage(
            "--backup/--restore cannot be combined with a subcommand; use 'xfetch config backup' or 'xfetch config restore' instead.".to_string(),
        ));
    }

    let other_action = cli.gen_config
        || cli.list_layouts
        || cli.list_modules
        || cli.clean_cache
        || cli.daemon
        || cli.daemon_stop
        || cli.no_daemon_live
        || cli.daemon_live_stop
        || cli.daemon_live_reload
        || !cli.get.is_empty()
        || cli.modules.is_some()
        || cli.template.is_some()
        || cli.format.is_some();
    if (cli.backup || cli.restore) && other_action {
        return Err(XFetchError::Usage(
            "--backup/--restore cannot be combined with another action flag.".to_string(),
        ));
    }

    Ok(())
}
