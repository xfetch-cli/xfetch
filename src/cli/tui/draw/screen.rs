//! Screen positioning and pane orchestration.

use crossterm::cursor::MoveTo;
use crossterm::queue;
use crossterm::style::{Attribute, Print, ResetColor, SetAttribute};
use crossterm::terminal::{self, Clear, ClearType};
use std::io::{self, Write, stdout};

use super::fit::fit_plain;
use super::frame::{draw_options, draw_preview};
use super::layout::preview_height;

pub(crate) struct Screen<'a> {
    pub title: &'a str,
    pub help: &'a str,
    pub preview: &'a [String],
    pub options_title: &'a str,
    pub options: &'a [(bool, String)],
    pub status: &'a str,
}

pub(crate) fn draw(screen: &Screen<'_>) -> io::Result<()> {
    let (width, height) = terminal::size()?;
    let width = width as usize;
    let height = height as usize;
    let mut out = stdout();

    queue!(out, MoveTo(0, 0), Clear(ClearType::All))?;
    if width < 40 || height < 12 {
        queue!(
            out,
            Print(fit_plain(
                "terminal too small for xfetch --tui (need at least 40x12)",
                width
            ))
        )?;
        out.flush()?;
        return Ok(());
    }

    queue!(
        out,
        SetAttribute(Attribute::Bold),
        Print(fit_plain(screen.help, width)),
        SetAttribute(Attribute::Reset),
        ResetColor
    )?;

    let preview_height = preview_height(height);
    draw_preview(
        &mut out,
        1,
        preview_height,
        width,
        screen.title,
        screen.preview,
    )?;

    let options_top = 1 + preview_height + 1;
    let status_row = height.saturating_sub(1);
    let options_height = status_row.saturating_sub(options_top);
    draw_options(
        &mut out,
        options_top,
        options_height,
        width,
        screen.options_title,
        screen.options,
    )?;

    queue!(
        out,
        MoveTo(0, status_row as u16),
        Print(fit_plain(&format!(" {} ", screen.status), width))
    )?;
    out.flush()
}
