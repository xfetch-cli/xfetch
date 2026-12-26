use super::super::frame::print_logo_line;
use super::super::{LOGO_INFO_GAP, truncate_line};
use crate::config::Config;
use crossterm::cursor::MoveToColumn;
use crossterm::execute;
use crossterm::style::Print;
use std::io::stdout;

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
    let term_width = crate::ui::terminal_size()
        .map(|(w, _)| w as usize)
        .unwrap_or(80)
        .max(1);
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
