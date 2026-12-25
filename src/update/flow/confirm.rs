use super::options::UpdateOptions;
use semver::Version;
use std::io::{IsTerminal, Write};

/// Asks for confirmation unless `--yes` was passed.
pub(crate) fn confirm(version: &Version, options: &UpdateOptions) -> Result<bool, String> {
    if options.yes {
        return Ok(true);
    }
    if !std::io::stdin().is_terminal() {
        return Err(format!(
            "Refusing to install xfetch {} without confirmation in a non-interactive shell; \
             re-run with --yes",
            version
        ));
    }

    print!("Update to xfetch {}? [Y/n] ", version);
    std::io::stdout()
        .flush()
        .map_err(|err| format!("Failed to write prompt: {}", err))?;

    let mut answer = String::new();
    std::io::stdin()
        .read_line(&mut answer)
        .map_err(|err| format!("Failed to read confirmation: {}", err))?;
    let answer = answer.trim().to_ascii_lowercase();
    Ok(answer.is_empty() || answer == "y" || answer == "yes")
}
