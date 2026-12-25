use crate::update::UpdateOutcome;

/// Windows reports a locked `cargo install` as actionable instructions instead
/// of a hard failure: the user usually only has to close another xfetch process.
pub(crate) fn cargo_failure(command: &str) -> Result<UpdateOutcome, String> {
    Ok(UpdateOutcome::Manual {
        message: format!(
            "cargo install could not replace the running binary.\n\
             Close any other xfetch processes and run:\n  {}",
            command
        ),
    })
}

/// A missing `cargo` is actionable on Windows rather than a hard failure.
pub(crate) fn cargo_spawn_failure(command: &str, err: &str) -> Result<UpdateOutcome, String> {
    Ok(UpdateOutcome::Manual {
        message: format!(
            "Failed to run cargo: {}\nClose any other xfetch processes and run:\n  {}",
            err, command
        ),
    })
}
