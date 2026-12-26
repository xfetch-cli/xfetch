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
    let linux_fast_paths = crate::info::platform::cli_fast_paths_enabled();
    if linux_fast_paths && version_only(&raw) {
        println!("xfetch {}", env!("CARGO_PKG_VERSION"));
        return None;
    }
    let help = help_requested(&raw);
    if help {
        if has_flag(&raw, "--tui") {
            print!("{TUI_HELP}");
            return None;
        }
        if has_flag(&raw, "--share") {
            print!("{SHARE_HELP}");
            return None;
        }
    }

    let customize_help = if linux_fast_paths {
        help && !root_help_only(&raw)
    } else {
        true
    };
    let command = build_command(customize_help);
    let matches = command.get_matches_from(raw);
    match Cli::from_arg_matches(&matches) {
        Ok(cli) => Some(cli),
        Err(err) => err.exit(),
    }
}

fn version_only(args: &[OsString]) -> bool {
    args.len() == 2 && (args[1] == "--version" || args[1] == "-V")
}

fn root_help_only(args: &[OsString]) -> bool {
    args.len() == 2 && (args[1] == "--help" || args[1] == "-h")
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
