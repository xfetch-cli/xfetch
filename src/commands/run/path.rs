use std::path::PathBuf;

use crate::addons::model::AddonKind;
use crate::commands::find_command_binary;

pub(super) fn command_path(name: &str) -> Result<PathBuf, String> {
    find_command_binary(name)
        .or_else(|| AddonKind::Command.installed_path(name))
        .ok_or_else(|| format!("Command '{name}' is not installed"))
}
