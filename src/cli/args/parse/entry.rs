use clap::FromArgMatches;
use std::ffi::OsString;

use crate::cli::args::Cli;

use super::command::build_command;
use super::help::{SHARE_HELP, TUI_HELP};

/// Parses the CLI with context-aware help.
///
/// Global flags stay accepted at every level, but each subcommand's help only
/// lists the global options relevant to that command level. `--tui --help` and
/// `--share --help` print their mode-specific help instead of the root help.
pub fn parse_args() -> Option<Cli> {
    let raw: Vec<OsString> = std::env::args_os().collect();
    if help_requested(&raw) {
        if has_flag(&raw, "--tui") {
            print!("{TUI_HELP}");
            return None;
        }
        if has_flag(&raw, "--share") {
            print!("{SHARE_HELP}");
            return None;
        }
    }

    let command = build_command();
    let matches = command.get_matches_from(raw);
    match Cli::from_arg_matches(&matches) {
        Ok(cli) => Some(cli),
        Err(err) => err.exit(),
    }
}

fn help_requested(args: &[OsString]) -> bool {
    args.iter()
        .skip(1)
        .take_while(|arg| arg.as_os_str() != "--")
        .any(|arg| arg == "-h" || arg == "--help")
}

fn has_flag(args: &[OsString], flag: &str) -> bool {
    args.iter()
        .skip(1)
        .take_while(|arg| arg.as_os_str() != "--")
        .any(|arg| arg == flag)
}
