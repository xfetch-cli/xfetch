use crate::cli::args::Cli;
use crate::cli::{Context, overrides, settings, share, tui};
use crate::error::XFetchError;

use super::{commands, early, maintenance};

pub fn run(mut cli: Cli) -> Result<(), XFetchError> {
    if cli.share {
        if !share::args_allowed() {
            return Err(XFetchError::Usage(
                "Use xfetch --share, xfetch --share --json, or xfetch --share --config <path>."
                    .to_string(),
            ));
        }
        return share::run(&cli);
    }

    if cli.tui {
        if !tui::args_allowed() {
            return Err(XFetchError::Usage(
                "Use xfetch --tui [--config <path>].".to_string(),
            ));
        }
        settings::init(&cli);
        return tui::run(&cli);
    }

    settings::init(&cli);
    overrides::validate(&cli)?;
    let overrides = overrides::build(&cli);
    let ctx = Context {
        config_path: cli.config.clone(),
        overrides,
    };
    let json = cli.json;

    if let Some(result) = early::handle(&cli, json) {
        return result;
    }
    if let Some(result) = maintenance::handle(&cli, json) {
        return result;
    }
    commands::run(&mut cli, &ctx, json)
}
