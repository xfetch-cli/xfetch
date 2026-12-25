use std::path::Path;
use std::process::Command;

use super::validate::{validate_reference, validate_repo};

const GIT_CMD: &str = "git";

/// Runs `git clone --depth 1 -- <repo> <dest>` with the option terminator so a
/// repository value can never be interpreted as a git flag, then checks out
/// `reference` (branch, tag or commit) when one is supplied.
pub fn clone_repository(
    repo: &str,
    dest: &Path,
    label: &str,
    reference: Option<&str>,
) -> Result<(), String> {
    validate_repo(repo)?;
    if let Some(reference) = reference {
        validate_reference(reference)?;
    }

    let mut command = Command::new(GIT_CMD);
    command
        .args(["clone", "--depth", "1", "--"])
        .arg(repo)
        .arg(dest);
    let status = crate::runtime::run_command_status(&mut command)
        .map_err(|err| format!("Failed to run git: {}. Is git installed?", err))?;

    if !status.success() {
        return Err(format!("Failed to clone {} repository", label));
    }

    if let Some(reference) = reference {
        run_git(
            dest,
            &["fetch", "--depth", "1", "--", "origin", reference],
            label,
        )?;
        run_git(dest, &["checkout", "--detach", "FETCH_HEAD"], label)?;
    }

    Ok(())
}

fn run_git(dest: &Path, args: &[&str], label: &str) -> Result<(), String> {
    let mut command = Command::new(GIT_CMD);
    command
        .args(["-c", "advice.detachedHead=false"])
        .arg("-C")
        .arg(dest)
        .args(args);
    let status = crate::runtime::run_command_status(&mut command)
        .map_err(|err| format!("Failed to run git: {}. Is git installed?", err))?;

    if !status.success() {
        return Err(format!(
            "Failed to check out the requested reference in the {} repository",
            label
        ));
    }
    Ok(())
}
