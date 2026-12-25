use crate::error::XFetchError;
use crate::runtime;
use std::io::IsTerminal;

pub(super) fn confirm(purge: bool, yes: bool) -> Result<bool, XFetchError> {
    if yes {
        return Ok(true);
    }
    if std::io::stdin().is_terminal() {
        eprint!(
            "Remove the xfetch binary{}? [y/N]: ",
            if purge { " and its config/data" } else { "" }
        );
        let mut answer = String::new();
        std::io::stdin()
            .read_line(&mut answer)
            .map_err(|err| XFetchError::Fatal(format!("cannot read confirmation: {err}")))?;
        if !matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes") {
            runtime::info("Uninstall cancelled.");
            return Ok(false);
        }
        Ok(true)
    } else {
        Err(XFetchError::Usage(
            "refusing to uninstall without --yes in non-interactive mode".to_string(),
        ))
    }
}
