use std::fs;

use crate::commands::COMMAND_PREFIX;

use super::source::build_and_install_command;

pub(super) fn install_remote_command(
    name: &str,
    repo_url: &str,
    sha256: Option<&str>,
    reference: Option<&str>,
) -> Result<(), String> {
    crate::install_support::validate_repo(repo_url)?;
    let work_dir = crate::install_support::temp_work_dir(COMMAND_PREFIX, name)?;
    let temp_dir = work_dir.join("repo");

    let repo_display = repo_url.trim_end_matches(".git");
    crate::runtime::info(format!("Fetching command '{name}' from {repo_display}..."));

    if let Err(err) =
        crate::install_support::clone_repository(repo_url, &temp_dir, "command", reference)
    {
        let _ = fs::remove_dir_all(&work_dir);
        return Err(err);
    }

    let command_path = crate::install_support::find_remote_source_dir(&temp_dir, name, "commands");

    let Some(command_path) = command_path else {
        let _ = fs::remove_dir_all(&work_dir);
        return Err(format!(
            "Command '{name}' not found in repository '{repo_display}'.\n\
             Available commands live in the repository root or under commands/commands"
        ));
    };

    let result = build_and_install_command(&command_path, sha256);
    let _ = fs::remove_dir_all(&work_dir);
    result
}
