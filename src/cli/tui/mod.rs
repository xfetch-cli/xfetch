//! Interactive terminal preview (`xfetch --tui`).
//!
//! Top pane: the configured fetch with its theme, layout and (when set by the
//! user) its ASCII or image logo. Bottom pane: live options. Core modules only;
//! info plugins, config providers, effects and daemons are intentionally not
//! executed in the preview.

mod app;
mod draw;
mod fields;
mod logo;
mod modules;
mod platform;
mod preview;
mod save;

use crate::cli::args::Cli;
use crate::error::XFetchError;
use std::ffi::OsStr;
use std::io::{self, IsTerminal, stdout};

pub(crate) fn args_allowed() -> bool {
    allowed_args(std::env::args_os().skip(1))
}

fn allowed_args<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let mut expect_config = false;
    for arg in args {
        if expect_config {
            expect_config = false;
            continue;
        }
        match arg.as_ref().to_str() {
            Some("--tui") => {}
            Some("-c" | "--config") => expect_config = true,
            Some(value)
                if value.starts_with("--config=")
                    || (value.starts_with("-c") && value.len() > 2 && !value.starts_with("--")) => {
            }
            _ => return false,
        }
    }
    !expect_config
}

pub(crate) fn run(cli: &Cli) -> Result<(), XFetchError> {
    if !stdout().is_terminal() || !io::stdin().is_terminal() {
        return Err(XFetchError::Usage(
            "--tui requires an interactive terminal".to_string(),
        ));
    }
    let mut app = app::App::new(cli);
    app.run().map_err(|err| XFetchError::Fatal(err.to_string()))
}

#[cfg(test)]
mod tests {
    use super::allowed_args;

    #[test]
    fn allowed_args_accepts_only_tui_and_config() {
        assert!(allowed_args(["--tui", "--config", "x.jsonc"]));
        assert!(allowed_args(["--tui", "--config=x.jsonc"]));
        assert!(!allowed_args(["--tui", "--json"]));
        assert!(!allowed_args(["--tui", "--config"]));
    }
}
