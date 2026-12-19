//! Terminal lifecycle and the small number of platform-shaped details.
//!
//! Crossterm and ANSI already abstract almost everything; this layer keeps the
//! raw-mode/alternate-screen lifecycle together and leaves room for Windows
//! terminal quirks without spreading cfgs through the TUI.

use crossterm::cursor::{Hide, Show};
use crossterm::event::{DisableBracketedPaste, EnableBracketedPaste};
use crossterm::execute;
use crossterm::queue;
use crossterm::style::{Attribute, ResetColor, SetAttribute};
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use std::io::{self, stdout};

#[cfg(not(any(unix, windows)))]
mod other;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

#[cfg(not(any(unix, windows)))]
pub(crate) use other::logo_width_cells;
#[cfg(unix)]
pub(crate) use unix::logo_width_cells;
#[cfg(windows)]
pub(crate) use windows::logo_width_cells;

/// Enter the alternate screen and raw mode, restoring both on drop.
pub(crate) struct TerminalSession {
    active: bool,
}

impl TerminalSession {
    pub(crate) fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        if let Err(err) = execute!(stdout(), EnterAlternateScreen, Hide, EnableBracketedPaste) {
            let _ = disable_raw_mode();
            return Err(err);
        }
        Ok(Self { active: true })
    }

    pub(crate) fn restore(&mut self) {
        if !self.active {
            return;
        }
        self.active = false;
        restore_terminal();
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        self.restore();
    }
}

/// Restores the terminal state; safe to call from a panic hook or Drop.
pub(crate) fn restore_terminal() {
    let _ = disable_raw_mode();
    let _ = queue!(
        stdout(),
        DisableBracketedPaste,
        ResetColor,
        SetAttribute(Attribute::Reset),
        Show,
        LeaveAlternateScreen
    );
    use std::io::Write;
    let _ = stdout().flush();
}
