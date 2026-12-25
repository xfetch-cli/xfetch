use super::super::{DEFAULT_LOGO_COLOR, LOGO_INFO_GAP, truncate_line, visible_width};
use super::geometry::FrameGeometry;
use crate::config::Config;
use crate::plugins::AnimationFrame;
use crossterm::execute;
use crossterm::style::{Print, ResetColor, SetForegroundColor};
use std::io::Stdout;

pub fn render_frame(
    out: &mut Stdout,
    frame: &AnimationFrame,
    geometry: &FrameGeometry,
    content_lines: &[String],
    config: &Config,
    force_plain_logo: bool,
) {
    for i in 0..geometry.max_lines {
        let ascii_line = frame.lines.get(i).map(|line| line.as_str()).unwrap_or("");
        print_logo_line(
            out,
            ascii_line,
            geometry.max_logo_width,
            config,
            force_plain_logo,
        );
        let _ = execute!(out, Print(LOGO_INFO_GAP));
        if i < content_lines.len() {
            let line = truncate_line(&content_lines[i], geometry.available_content_width);
            let _ = execute!(out, Print(&line));
        }
        let _ = execute!(out, Print("\n"));
    }
}

pub fn print_logo_line(
    out: &mut Stdout,
    ascii_line: &str,
    ascii_width: usize,
    config: &Config,
    force_plain_logo: bool,
) {
    let is_custom_ascii =
        config.no_color || force_plain_logo || config.ascii.is_some() || config.logo_path.is_some();
    let visible_len = visible_width(ascii_line);
    let padding = ascii_width.saturating_sub(visible_len);

    if is_custom_ascii {
        let _ = execute!(out, Print(format!("{}{}", ascii_line, " ".repeat(padding))));
    } else {
        let _ = execute!(
            out,
            SetForegroundColor(DEFAULT_LOGO_COLOR),
            Print(format!("{}{}", ascii_line, " ".repeat(padding))),
            ResetColor
        );
    }
}
