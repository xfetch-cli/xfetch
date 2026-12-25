use super::truncate::truncate_line;
use crate::config::Config;
use crate::ui::print::{FrameGeometry, LOGO_INFO_GAP};

const DEFAULT_LOGO_SGR: &str = "\x1b[38;2;128;128;128m";
const RESET_SGR: &str = "\x1b[0m";

fn visible_width(value: &str) -> usize {
    let stripped = console::strip_ansi_codes(value);
    console::measure_text_width(&stripped)
}

fn append_logo_line(
    buf: &mut String,
    ascii_line: &str,
    ascii_width: usize,
    config: &Config,
    force_plain_logo: bool,
) {
    let is_custom_ascii =
        config.no_color || force_plain_logo || config.ascii.is_some() || config.logo_path.is_some();
    let padding = ascii_width.saturating_sub(visible_width(ascii_line));
    if is_custom_ascii {
        buf.push_str(ascii_line);
        buf.push_str(&" ".repeat(padding));
    } else {
        buf.push_str(DEFAULT_LOGO_SGR);
        buf.push_str(ascii_line);
        buf.push_str(&" ".repeat(padding));
        buf.push_str(RESET_SGR);
    }
}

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
    buf.push_str(LOGO_INFO_GAP);
    if let Some(line) = content_line {
        buf.push_str(&truncate_line(line, geometry.available_content_width));
    }
    buf.push_str("\x1b[K");
}
