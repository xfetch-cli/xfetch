use super::super::prefix_width;
use super::row::render_section_row;
use crate::config::Config;
use crate::ui::nodes::RenderNode;
use crate::ui::renders::SECTION_COLOR;
use console::strip_ansi_codes;

pub(super) fn render_group_box(
    title: &str,
    children: &[RenderNode],
    config: &Config,
) -> Vec<String> {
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
