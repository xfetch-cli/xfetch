//! ANSI-aware and plain text fitting for terminal cells.

use console::strip_ansi_codes;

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
