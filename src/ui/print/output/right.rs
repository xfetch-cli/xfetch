use super::super::frame::print_logo_line;
use super::super::{LOGO_INFO_GAP, truncate_line, visible_width};
use crate::config::Config;
use crossterm::execute;
use crossterm::style::Print;
use std::io::stdout;

pub fn right_columns(term_width: usize, logo_width: usize, gap: usize) -> (usize, usize) {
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
    let term_width = crate::ui::terminal_size()
        .map(|(w, _)| w as usize)
        .unwrap_or(80);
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
