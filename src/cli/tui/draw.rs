//! Screen layout and text fitting. The preview may contain SGR colors; the
//! options list is plain text.

use console::strip_ansi_codes;
use crossterm::cursor::MoveTo;
use crossterm::queue;
use crossterm::style::{Attribute, Print, ResetColor, SetAttribute};
use crossterm::terminal::{self, Clear, ClearType};
use std::io::{self, Write, stdout};

pub(crate) fn preview_height(height: usize) -> usize {
    let max = height.saturating_sub(8).max(5);
    (height * 55 / 100).clamp(5, max)
}

pub(crate) fn options_height(height: usize) -> usize {
    let top = 1 + preview_height(height) + 1;
    height.saturating_sub(1).saturating_sub(top)
}

pub(crate) struct Screen<'a> {
    pub title: &'a str,
    pub help: &'a str,
    pub preview: &'a [String],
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
    draw_options(&mut out, options_top, options_height, width, screen.options)?;

    queue!(
        out,
        MoveTo(0, status_row as u16),
        Print(fit_plain(&format!(" {} ", screen.status), width))
    )?;
    out.flush()
}

fn draw_preview(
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

fn draw_options(
    out: &mut impl Write,
    y: usize,
    height: usize,
    width: usize,
    options: &[(bool, String)],
) -> io::Result<()> {
    if height < 3 || width < 4 {
        return Ok(());
    }
    let inner = width.saturating_sub(2);
    queue!(
        out,
        MoveTo(0, y as u16),
        Print(format!(
            "┌─ options {}┐",
            "─".repeat(inner.saturating_sub(10))
        ))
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

/// Truncate/pad ANSI text to exactly `width` visible cells, preserving SGR.
pub(crate) fn fit_ansi(value: &str, width: usize) -> String {
    if width == 0 {
        return String::new();
    }
    let mut out = crate::ui::truncate_line(value, width);
    let visible = console::measure_text_width(&strip_ansi_codes(&out));
    if visible < width {
        out.push_str(&" ".repeat(width - visible));
    }
    out
}

pub(crate) fn fit_plain(value: &str, width: usize) -> String {
    if console::measure_text_width(value) <= width {
        return value.to_string();
    }
    let limit = width.saturating_sub(3);
    let mut out = String::new();
    let mut used = 0;
    for ch in value.chars() {
        let ch_width = console::measure_text_width(&ch.to_string());
        if used + ch_width > limit {
            break;
        }
        out.push(ch);
        used += ch_width;
    }
    out.push_str("...");
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ans_fitting_pads_to_exact_width() {
        let line = "\x1b[31mred\x1b[0m";
        let fitted = fit_ansi(line, 6);
        assert_eq!(console::measure_text_width(&strip_ansi_codes(&fitted)), 6);
        assert!(fitted.contains("\x1b[31m"));
    }

    #[test]
    fn plain_fitting_truncates_long_text() {
        assert_eq!(fit_plain("abcdef", 4), "a...");
    }

    #[test]
    fn preview_height_never_panics_on_small_terminals() {
        for height in 0..40 {
            let _ = preview_height(height);
            let _ = options_height(height);
        }
    }
}
