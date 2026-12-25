use super::super::{BORDER_COLOR, BOX_PADDING, flatten_nodes, get_color_code};
use crate::config::Config;
use crate::ui::nodes::RenderNode;
use console::strip_ansi_codes;

pub fn render_side_block(nodes: &[RenderNode], config: &Config) -> Vec<String> {
    let mut lines = Vec::new();
    let flat_items = flatten_nodes(nodes);

    let max_key_len = flat_items
        .iter()
        .map(|(_, _, icon)| console::measure_text_width(&strip_ansi_codes(icon)))
        .max()
        .unwrap_or(0);
    let max_val_len = flat_items
        .iter()
        .map(|(_, v, _)| console::measure_text_width(&strip_ansi_codes(v)))
        .max()
        .unwrap_or(0);

    let left_width = max_key_len + BOX_PADDING;
    let right_width = max_val_len + BOX_PADDING;

    let top = format!(
        "\x1b[{}m╭{}╮\x1b[0m \x1b[{}m╭{}╮\x1b[0m",
        BORDER_COLOR,
        "─".repeat(left_width),
        BORDER_COLOR,
        "─".repeat(right_width)
    );
    lines.push(top);

    for (key, val, icon) in flat_items {
        let color_code = get_color_code(&key, config);
        let key_str = format!(
            "\x1b[{}m{:<width$}\x1b[0m",
            color_code,
            icon,
            width = max_key_len
        );

        let val_stripped_len = console::measure_text_width(&strip_ansi_codes(&val));
        let padding = max_val_len - val_stripped_len;

        let line = format!(
            "\x1b[{}m│\x1b[0m {} \x1b[{}m│\x1b[0m \x1b[{}m│\x1b[0m {}{} \x1b[{}m│\x1b[0m",
            BORDER_COLOR,
            key_str,
            BORDER_COLOR,
            BORDER_COLOR,
            val,
            " ".repeat(padding),
            BORDER_COLOR
        );
        lines.push(line);
    }

    let bottom = format!(
        "\x1b[{}m╰{}╯\x1b[0m \x1b[{}m╰{}╯\x1b[0m",
        BORDER_COLOR,
        "─".repeat(left_width),
        BORDER_COLOR,
        "─".repeat(right_width)
    );
    lines.push(bottom);

    lines
}
