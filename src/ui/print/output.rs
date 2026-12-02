use super::frame::print_logo_line;
use super::{LOGO_INFO_GAP, truncate_line, visible_width};
use crate::config::Config;
use crossterm::cursor::MoveToColumn;
use crossterm::execute;
use crossterm::style::Print;
use crossterm::terminal::size;
use std::io::stdout;

pub fn print_stacked_output(
    ascii_lines: Vec<String>,
    image_printed: bool,
    image_height: usize,
    content_lines: Vec<String>,
    _config: &Config,
    logo_first: bool,
) {
    let mut out = stdout();

    if image_printed && !ascii_lines.is_empty() {
        let (first, second) = if logo_first {
            (&ascii_lines, &content_lines)
        } else {
            (&content_lines, &ascii_lines)
        };
        for line in first {
            let _ = execute!(out, Print(line), Print("\n"));
        }
        if !second.is_empty() {
            let _ = execute!(out, Print("\n"));
            for line in second {
                let _ = execute!(out, Print(line), Print("\n"));
            }
        }
        return;
    }

    if image_printed {
        for _ in 0..image_height {
            let _ = execute!(out, Print("\n"));
        }
        if !content_lines.is_empty() {
            let _ = execute!(out, Print("\n"));
            for line in &content_lines {
                let _ = execute!(out, Print(line), Print("\n"));
            }
        }
        return;
    }

    if logo_first {
        for line in &ascii_lines {
            let _ = execute!(out, Print(line), Print("\n"));
        }
        if !content_lines.is_empty() {
            let _ = execute!(out, Print("\n"));
            for line in &content_lines {
                let _ = execute!(out, Print(line), Print("\n"));
            }
        }
    } else {
        for line in &content_lines {
            let _ = execute!(out, Print(line), Print("\n"));
        }
        if !ascii_lines.is_empty() {
            let _ = execute!(out, Print("\n"));
            for line in &ascii_lines {
                let _ = execute!(out, Print(line), Print("\n"));
            }
        }
    }
}

pub fn print_output(
    ascii_lines: Vec<String>,
    image_printed: bool,
    ascii_width: usize,
    image_height: usize,
    content_lines: Vec<String>,
    config: &Config,
    force_plain_logo: bool,
) {
    let mut out = stdout();

    // Some pseudo-terminals report a zero width (CI, `script` without stty);
    // clamp so the geometry math below never divides by zero.
    let term_width = size().map(|(w, _)| w as usize).unwrap_or(80).max(1);
    let gap_base = config.logo_gap.unwrap_or(12) as usize;
    let gap = console::measure_text_width(LOGO_INFO_GAP) + gap_base;

    let text_column = ascii_width + gap;
    let mut max_content_width = term_width.saturating_sub(text_column);

    if max_content_width < 10 && term_width > 40 {
        max_content_width = term_width.saturating_sub(ascii_width.max(12));
    }

    let text_height = content_lines.len();
    let logo_height = if image_printed {
        image_height
    } else {
        ascii_lines.len()
    };
    let max_lines = std::cmp::max(logo_height, text_height);

    for i in 0..max_lines {
        if image_printed {
            let _ = execute!(out, MoveToColumn(text_column as u16));
        } else {
            let ascii_line = if i < ascii_lines.len() {
                &ascii_lines[i]
            } else {
                ""
            };
            print_logo_line(&mut out, ascii_line, ascii_width, config, force_plain_logo);
            // A broken pipe (`xfetch | head`) must stop quietly, not panic.
            let _ = execute!(out, Print(LOGO_INFO_GAP));
        }

        if i < content_lines.len() {
            let line = truncate_line(&content_lines[i], max_content_width);
            let _ = execute!(out, Print(&line));
        }
        let _ = execute!(out, Print("\n"));
    }
}

pub(super) fn right_columns(term_width: usize, logo_width: usize, gap: usize) -> (usize, usize) {
    let content_width = term_width.saturating_sub(logo_width + gap);
    let spacer = term_width.saturating_sub(content_width + logo_width);
    (content_width, spacer)
}

/// Renders the text column on the left and the logo/image on the right.
pub fn print_output_right(
    ascii_lines: Vec<String>,
    image_printed: bool,
    ascii_width: usize,
    image_height: usize,
    content_lines: Vec<String>,
    config: &Config,
    force_plain_logo: bool,
) {
    let mut out = stdout();
    let term_width = size().map(|(w, _)| w as usize).unwrap_or(80);
    let term_width = if term_width == 0 { 80 } else { term_width };
    let gap_base = config.logo_gap.unwrap_or(12) as usize;
    let gap = console::measure_text_width(LOGO_INFO_GAP) + gap_base;
    let (content_width, ascii_spacer) = right_columns(term_width, ascii_width, gap);

    let text_height = content_lines.len();
    let logo_height = if image_printed {
        image_height
    } else {
        ascii_lines.len()
    };
    let max_lines = std::cmp::max(logo_height, text_height);

    for i in 0..max_lines {
        if content_width > 0 {
            if i < content_lines.len() {
                let line = truncate_line(&content_lines[i], content_width);
                let visible = visible_width(&line);
                let _ = execute!(
                    out,
                    Print(format!(
                        "{}{}",
                        line,
                        " ".repeat(content_width.saturating_sub(visible))
                    ))
                );
            } else {
                let _ = execute!(out, Print(" ".repeat(content_width)));
            }
        }

        if !image_printed {
            let _ = execute!(out, Print(" ".repeat(ascii_spacer)));
            let ascii_line = ascii_lines.get(i).map(String::as_str).unwrap_or("");
            print_logo_line(&mut out, ascii_line, ascii_width, config, force_plain_logo);
        }
        let _ = execute!(out, Print("\n"));
    }
}
