use super::super::push;
use crate::cli::doctor::report::Status;
use std::io::IsTerminal;

pub(super) fn check_stdout(checks: &mut Vec<crate::cli::doctor::Check>) {
    let is_tty = std::io::stdout().is_terminal();
    push(
        checks,
        "terminal",
        "stdout",
        if is_tty { Status::Ok } else { Status::Warn },
        if is_tty {
            "tty".to_string()
        } else {
            "not a tty (images and effects are disabled)".to_string()
        },
    );
}

pub(super) fn check_size(checks: &mut Vec<crate::cli::doctor::Check>) -> usize {
    match crossterm::terminal::size() {
        Ok((width, height)) if width > 0 && height > 0 => {
            push(
                checks,
                "terminal",
                "size",
                Status::Ok,
                format!("{width}x{height}"),
            );
            width as usize
        }
        _ => {
            push(
                checks,
                "terminal",
                "size",
                Status::Warn,
                "unavailable (falls back to 80x24 geometry)".to_string(),
            );
            80
        }
    }
}
