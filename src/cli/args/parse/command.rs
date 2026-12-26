use clap::{Command, CommandFactory};

use crate::cli::args::Cli;

use super::globals::globals_for;

pub(super) fn build_command(customize_help: bool) -> Command {
    if !customize_help {
        return Cli::command();
    }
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
