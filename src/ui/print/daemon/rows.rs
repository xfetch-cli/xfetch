use super::super::frame::FrameGeometry;
use super::super::{DEFAULT_LOGO_COLOR, LOGO_INFO_GAP, truncate_line, visible_width};
use crate::config::Config;
use crossterm::Command;
use crossterm::style::{Print, ResetColor, SetForegroundColor};
use crossterm::terminal::{Clear, ClearType};

#[cfg(unix)]
fn append_logo_line(
    buf: &mut String,
    ascii_line: &str,
    ascii_width: usize,
    config: &Config,
    force_plain_logo: bool,
) {
    let is_custom_ascii =
        config.no_color || force_plain_logo || config.ascii.is_some() || config.logo_path.is_some();
    let visible_len = visible_width(ascii_line);
    let padding = ascii_width.saturating_sub(visible_len);
    let text = format!("{}{}", ascii_line, " ".repeat(padding));

    if is_custom_ascii {
        let _ = Print(text).write_ansi(buf);
    } else {
        let _ = SetForegroundColor(DEFAULT_LOGO_COLOR).write_ansi(buf);
        let _ = Print(text).write_ansi(buf);
        let _ = ResetColor.write_ansi(buf);
    }
}

#[cfg(unix)]
pub(super) fn append_daemon_row(
    buf: &mut String,
    ascii_line: &str,
    content_line: Option<&str>,
    geometry: &FrameGeometry,
    config: &Config,
    force_plain_logo: bool,
) {
    append_logo_line(
        buf,
        ascii_line,
        geometry.max_logo_width,
        config,
        force_plain_logo,
    );
    let _ = Print(LOGO_INFO_GAP).write_ansi(buf);
    if let Some(line) = content_line {
        let line = truncate_line(line, geometry.available_content_width);
        let _ = Print(line).write_ansi(buf);
    }
    let _ = Clear(ClearType::UntilNewLine).write_ansi(buf);
}
