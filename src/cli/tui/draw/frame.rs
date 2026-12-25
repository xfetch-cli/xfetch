//! Preview and options pane frame rendering.

use crossterm::cursor::MoveTo;
use crossterm::queue;
use crossterm::style::{Attribute, Print, ResetColor, SetAttribute};
use std::io::{self, Write};

use super::fit::{fit_ansi, fit_plain};

pub(super) fn draw_preview(
    out: &mut impl Write,
    y: usize,
    height: usize,
    width: usize,
    title: &str,
    lines: &[String],
) -> io::Result<()> {
    if height < 3 || width < 4 {
        return Ok(());
    }
    let inner = width.saturating_sub(2);
    let title = fit_plain(title, inner.saturating_sub(3));
    let fill = inner.saturating_sub(console::measure_text_width(&title) + 3);
    queue!(
        out,
        MoveTo(0, y as u16),
        Print(format!("┌─ {} {}┐", title, "─".repeat(fill)))
    )?;
    for row in 0..height.saturating_sub(2) {
        let line = lines.get(row).map(String::as_str).unwrap_or("");
        let line = fit_ansi(line, inner.saturating_sub(1));
        queue!(
            out,
            MoveTo(0, (y + 1 + row) as u16),
            Print("│ "),
            Print(line),
            Print("│"),
            ResetColor,
            SetAttribute(Attribute::Reset)
        )?;
    }
    queue!(
        out,
        MoveTo(0, (y + height - 1) as u16),
        Print(format!("└{}┘", "─".repeat(inner)))
    )?;
    Ok(())
}

pub(super) fn draw_options(
    out: &mut impl Write,
    y: usize,
    height: usize,
    width: usize,
    title: &str,
    options: &[(bool, String)],
) -> io::Result<()> {
    if height < 3 || width < 4 {
        return Ok(());
    }
    let inner = width.saturating_sub(2);
    let title = fit_plain(title, inner.saturating_sub(3));
    let fill = inner.saturating_sub(console::measure_text_width(&title) + 3);
    queue!(
        out,
        MoveTo(0, y as u16),
        Print(format!("┌─ {} {}┐", title, "─".repeat(fill)))
    )?;
    for row in 0..height.saturating_sub(2) {
        let (selected, text) = options
            .get(row)
            .map(|(selected, text)| (*selected, text.as_str()))
            .unwrap_or((false, ""));
        if selected {
            queue!(out, SetAttribute(Attribute::Reverse))?;
        }
        let text = fit_plain(text, inner.saturating_sub(1));
        let pad = inner
            .saturating_sub(1)
            .saturating_sub(console::measure_text_width(&text));
        queue!(
            out,
            MoveTo(0, (y + 1 + row) as u16),
            Print(format!("│ {}{}│", text, " ".repeat(pad))),
            SetAttribute(Attribute::Reset),
            ResetColor
        )?;
    }
    queue!(
        out,
        MoveTo(0, (y + height - 1) as u16),
        Print(format!("└{}┘", "─".repeat(inner)))
    )?;
    Ok(())
}
