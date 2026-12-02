use super::super::{RenderNode, SECTION_COLOR, format_line, get_color_code};
use super::prefix_width;
use crate::config::Config;
use console::strip_ansi_codes;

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
