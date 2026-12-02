use super::RenderNode;
use super::{
    BORDER_COLOR, BOX_PADDING, SECTION_COLOR, display_key, flatten_nodes, format_line,
    get_color_code,
};
use crate::config::Config;
use console::strip_ansi_codes;

const DEFAULT_TREE_ICON: &str = "";
const TREE_LAST_PREFIX: &str = "└──";
const TREE_CHILD_PREFIX: &str = "├──";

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

pub fn render_tree(nodes: &[RenderNode], config: &Config) -> Vec<String> {
    let mut lines = Vec::new();

    for node in nodes {
        match node {
            RenderNode::Group { title, children } => {
                let icon = config
                    .icons
                    .get(title.to_lowercase().as_str())
                    .map(|s| s.as_str())
                    .unwrap_or(DEFAULT_TREE_ICON);
                let color_code = get_color_code(&title.to_lowercase(), config);

                lines.push(format!("\x1b[{}m{} {}\x1b[0m", color_code, icon, title));

                for (idx, child) in children.iter().enumerate() {
                    let is_last = idx == children.len() - 1;
                    let prefix = if is_last {
                        TREE_LAST_PREFIX
                    } else {
                        TREE_CHILD_PREFIX
                    };

                    if let RenderNode::Line {
                        key,
                        value,
                        icon: _,
                    } = child
                    {
                        let key_color = get_color_code(key, config);
                        if key.starts_with("plugin:") {
                            lines.push(format!(
                                "\x1b[{}m{}\x1b[0m \x1b[{}m{}\x1b[0m",
                                SECTION_COLOR, prefix, key_color, value
                            ));
                        } else {
                            let label = display_key(key, config);
                            if label.is_empty() {
                                lines.push(format!(
                                    "\x1b[{}m{}\x1b[0m \x1b[{}m{}\x1b[0m",
                                    SECTION_COLOR, prefix, key_color, value
                                ));
                            } else {
                                lines.push(format!(
                                    "\x1b[{}m{}\x1b[0m \x1b[{}m{}\x1b[0m {}",
                                    SECTION_COLOR, prefix, key_color, label, value
                                ));
                            }
                        }
                    }
                }
            }
            RenderNode::Line { key, value, icon } => {
                lines.push(format_line(key, value, icon, config));
            }
        }
    }
    lines
}

fn prefix_width(icon: &str, key: &str) -> usize {
    let icon_w = console::measure_text_width(icon);
    let key_w = console::measure_text_width(key);
    1 + icon_w + 1 + key_w + 2
}

pub fn render_section(nodes: &[RenderNode], config: &Config) -> Vec<String> {
    let mut lines = Vec::new();

    for node in nodes {
        match node {
            RenderNode::Group { title, children } => {
                let header = format!(
                    "\x1b[{}m──────\x1b[0m \x1b[1m{}\x1b[0m \x1b[{}m──────\x1b[0m",
                    SECTION_COLOR, title, SECTION_COLOR
                );
                lines.push(header);

                let indent = children
                    .iter()
                    .filter_map(|c| {
                        if let RenderNode::Line { icon, key, .. } = c {
                            if !icon.is_empty() {
                                Some(prefix_width(icon, key))
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    })
                    .max()
                    .unwrap_or(0);

                for child in children {
                    if let RenderNode::Line { key, value, icon } = child {
                        if icon.is_empty() && key.is_empty() {
                            lines.push(format!("\x1b[{}m│\x1b[0m {}", SECTION_COLOR, value));
                        } else if icon.is_empty() && key.starts_with("plugin:") {
                            let color_code = get_color_code(key, config);
                            lines.push(format!(
                                "\x1b[{}m│\x1b[0m \x1b[{}m{}\x1b[0m",
                                SECTION_COLOR, color_code, value
                            ));
                        } else if icon.is_empty() {
                            let color_code = get_color_code(key, config);
                            lines.push(format!(
                                "\x1b[{}m│\x1b[0m \x1b[{}m{:indent$}{}\x1b[0m",
                                SECTION_COLOR,
                                color_code,
                                "",
                                value,
                                indent = indent
                            ));
                        } else {
                            let key_color = get_color_code(key, config);
                            let label = display_key(key, config);
                            if label.is_empty() {
                                lines.push(format!(
                                    "\x1b[{}m│\x1b[0m \x1b[{}m{} {}\x1b[0m",
                                    SECTION_COLOR, key_color, icon, value
                                ));
                            } else {
                                let key_display = match config.key_width {
                                    Some(w) => format!("{:width$}:", label, width = w),
                                    None => format!("{}:", label),
                                };
                                lines.push(format!(
                                    "\x1b[{}m│\x1b[0m \x1b[{}m{} {}\x1b[0m {}",
                                    SECTION_COLOR, key_color, icon, key_display, value
                                ));
                            }
                        }
                    }
                }
                lines.push("".to_string());
            }
            RenderNode::Line { key, value, icon } => {
                if icon.is_empty() && key.is_empty() {
                    lines.push(format!("\x1b[{}m│\x1b[0m {}", SECTION_COLOR, value));
                } else if icon.is_empty() {
                    let color_code = get_color_code(key, config);
                    lines.push(format!(
                        "\x1b[{}m│\x1b[0m \x1b[{}m{}\x1b[0m",
                        SECTION_COLOR, color_code, value
                    ));
                } else {
                    lines.push(format_line(key, value, icon, config));
                }
            }
        }
    }
    lines
}

pub fn render_section_box(nodes: &[RenderNode], config: &Config) -> Vec<String> {
    let mut lines = Vec::new();
    let mut first = true;
    for node in nodes {
        match node {
            RenderNode::Group { title, children } => {
                if !first {
                    lines.push(String::new());
                }
                first = false;
                lines.extend(render_group_box(title, children, config));
            }
            RenderNode::Line { key, value, icon } => {
                if !first {
                    lines.push(String::new());
                }
                first = false;
                lines.push(render_section_row(key, value, icon, config, 0));
            }
        }
    }
    lines
}

fn render_group_box(title: &str, children: &[RenderNode], config: &Config) -> Vec<String> {
    let mut rows: Vec<String> = Vec::new();

    let indent = children
        .iter()
        .filter_map(|c| {
            if let RenderNode::Line { icon, key, .. } = c {
                if !icon.is_empty() {
                    Some(prefix_width(icon, key))
                } else {
                    None
                }
            } else {
                None
            }
        })
        .max()
        .unwrap_or(0);

    for child in children {
        match child {
            RenderNode::Group { title, children } => {
                rows.extend(render_group_box(title, children, config));
            }
            RenderNode::Line { key, value, icon } => {
                rows.push(render_section_row(key, value, icon, config, indent));
            }
        }
    }

    let mut inner_width = rows
        .iter()
        .map(|r| console::measure_text_width(&strip_ansi_codes(r)))
        .max()
        .unwrap_or(0);
    let title_width = console::measure_text_width(title);
    inner_width = inner_width.max(title_width + 1).max(1);
    let fill = inner_width - title_width - 1;

    let border = |s: String| format!("\x1b[{}m{}\x1b[0m", SECTION_COLOR, s);

    let mut lines = Vec::new();
    lines.push(border(format!("╭─ {} {}╮", title, "─".repeat(fill))));
    for row in rows {
        let pad = inner_width.saturating_sub(console::measure_text_width(&strip_ansi_codes(&row)));
        lines.push(border(format!("│ {} {}│", row, " ".repeat(pad))));
    }
    lines.push(border(format!("╰{}╯", "─".repeat(inner_width + 2))));
    lines
}

fn render_section_row(
    key: &str,
    value: &str,
    icon: &str,
    config: &Config,
    indent: usize,
) -> String {
    if icon.is_empty() && key.is_empty() {
        value.to_string()
    } else if icon.is_empty() && key.starts_with("plugin:") {
        let color_code = get_color_code(key, config);
        format!("\x1b[{}m{}\x1b[0m", color_code, value)
    } else if icon.is_empty() {
        let color_code = get_color_code(key, config);
        format!(
            "\x1b[{}m{:indent$}\x1b[0m{}",
            color_code,
            "",
            value,
            indent = indent
        )
    } else {
        format_line(key, value, icon, config)
    }
}
