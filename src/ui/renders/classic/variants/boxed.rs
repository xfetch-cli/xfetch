use crate::config::Config;
use crate::ui::renders::{BOX_PADDING, format_line_content};
use console::strip_ansi_codes;

pub(super) fn render_box(
    flat_items: Vec<(String, String, String)>,
    config: &Config,
) -> Vec<String> {
    let mut lines = Vec::new();
    let max_len = flat_items
        .iter()
        .map(|(k, v, i)| {
            let content = format_line_content(k, v, i, config);
            console::measure_text_width(&strip_ansi_codes(&content))
        })
        .max()
        .unwrap_or(0);

    let border_len = max_len + BOX_PADDING;
    lines.push(format!("╭{}╮", "─".repeat(border_len)));

    for (key, val, icon) in flat_items {
        let content = format_line_content(&key, &val, &icon, config);
        let visual_len = console::measure_text_width(&strip_ansi_codes(&content));
        let padding = max_len - visual_len;
        lines.push(format!("│ {} {}│", content, " ".repeat(padding)));
    }
    lines.push(format!("╰{}╯", "─".repeat(border_len)));
    lines
}
