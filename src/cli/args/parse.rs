use super::Cli;
use clap::{Command, CommandFactory, FromArgMatches};
use std::ffi::OsString;

const COMMON: &[&str] = &[
    "config",
    "json",
    "color",
    "no_color",
    "quiet",
    "verbose",
    "log_level",
    "log_json",
];

const COMMON_NET: &[&str] = &[
    "config",
    "json",
    "color",
    "no_color",
    "offline",
    "quiet",
    "verbose",
    "log_level",
    "log_json",
];

const FETCH_OVERRIDES: &[&str] = &[
    "config",
    "json",
    "color",
    "no_color",
    "offline",
    "no_cache",
    "quiet",
    "verbose",
    "log_level",
    "log_json",
    "layout",
    "theme",
    "modules",
];

const UPDATE_OPTIONS: &[&str] = &[
    "json",
    "color",
    "no_color",
    "offline",
    "quiet",
    "verbose",
    "log_level",
    "log_json",
];

const TUI_HELP: &str = "\
Interactive configuration editor with live preview.

Usage: xfetch --tui [OPTIONS]

Options:
  -c, --config <CONFIG>  Use a custom config file
  -h, --help             Print help

Key bindings:
  q, Ctrl-C         Quit (asks before discarding changes)
  s                 Save the current config or route
  r                 Re-probe the system and refresh the preview
  /                 Filter the current list
  :, Ctrl-P         Open the command palette
  ?                 Toggle the help overlay
  esc               Back one level or clear the filter
  Up/Down, j/k      Move the selection
  PgUp/PgDn         Move by page
  Home/End          Jump to first/last row
  enter             Open, edit or describe the selection
  space, Right      Toggle a module, addon or hook
  Left/Right        Change the selected value
  J/K               Reorder the selected module
  g, e, i, o        Group, rename, indent or outdent modules
  h                 Toggle the module in share_hide
  d                 Describe the selected command or layer
";

const SHARE_HELP: &str = "\
Print a plain report for sharing, hiding sensitive modules.

Usage: xfetch --share [OPTIONS]

Options:
      --share            Print a plain report with sensitive modules hidden
      --json             Emit machine-readable JSON
  -c, --config <CONFIG>  Use a custom config file
  -h, --help             Print help
";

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

fn build_command() -> Command {
    let mut command = Cli::command();
    command.build();
    command.mut_subcommands(|subcommand| customize(subcommand, ""))
}

fn customize(command: Command, parent: &str) -> Command {
    let name = command.get_name().to_string();
    let path = if parent.is_empty() {
        name
    } else {
        format!("{parent} {name}")
    };
    let keep = globals_for(&path);
    let command = command.mut_args(|arg| {
        let id = arg.get_id().as_str().to_string();
        let arg = if arg.is_global_set() && !keep.contains(&id.as_str()) {
            arg.hide(true)
        } else {
            arg
        };
        if id == "layout" && keep.contains(&"layout") {
            arg.help("Layout name override for the loaded config")
        } else {
            arg
        }
    });
    command.mut_subcommands(|subcommand| customize(subcommand, &path))
}

fn globals_for(path: &str) -> &'static [&'static str] {
    let top = path.split(' ').next().unwrap_or_default();
    match top {
        "plugin" | "extension" | "command" | "layer" | "effects" | "addon" | "theme" | "logo"
        | "wasm" => COMMON_NET,
        "doctor" | "run" => FETCH_OVERRIDES,
        "config" => COMMON,
        "update" => UPDATE_OPTIONS,
        "modules" => &["json"],
        "paths" | "env" => &["config", "json"],
        "build-info" | "self-uninstall" => &["json"],
        "completions" | "man" | "schema" => &[],
        _ => COMMON,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn help_for(path: &[&str]) -> String {
        let mut command = build_command();
        let mut current = command.find_subcommand_mut(path[0]).expect("subcommand");
        for name in &path[1..] {
            current = current
                .find_subcommand_mut(name)
                .expect("nested subcommand");
        }
        current.render_long_help().to_string()
    }

    fn has_option(help: &str, flag: &str) -> bool {
        help.lines()
            .any(|line| line.split_whitespace().next() == Some(flag))
    }

    #[test]
    fn subcommand_help_only_lists_relevant_global_flags() {
        let plugin = help_for(&["plugin"]);
        assert!(plugin.contains("--json"));
        assert!(plugin.contains("--offline"));
        assert!(plugin.contains("--config"));
        assert!(!has_option(&plugin, "--gen-config"));
        assert!(!has_option(&plugin, "--daemon"));
        assert!(!has_option(&plugin, "--layout"));
        assert!(!has_option(&plugin, "--template"));

        let install = help_for(&["plugin", "install"]);
        assert!(install.contains("--prebuilt"));
        assert!(install.contains("--sequential"));
        assert!(!has_option(&install, "--gen-config"));
        assert!(!has_option(&install, "--get"));

        let completions = help_for(&["completions"]);
        assert!(!has_option(&completions, "--json"));
        assert!(!has_option(&completions, "--config"));

        let doctor = help_for(&["doctor"]);
        assert!(has_option(&doctor, "--layout"));
        assert!(doctor.contains("Layout name override for the loaded config"));
        assert!(has_option(&doctor, "--theme"));
        assert!(doctor.contains("--network"));
        assert!(!has_option(&doctor, "--gen-config"));
    }
}
