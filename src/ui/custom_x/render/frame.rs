use super::super::template::{render_template, visual_len};
use super::row::Row;
use super::rows::build_rows;
use super::settings::Settings;
use super::width::compute_width;
use crate::config::Config;
use crate::ui::nodes::RenderNode;

/// Renders `"layout": "custom-x"`: every border line is a literal template the
/// user writes in `custom_x` config. `{fill}` repeats the `fill` character up
/// to the box width; `{title}` is replaced with the current group title.
/// Templates shorter than the box are extended with `fill`; longer ones define
/// the box width.
pub fn render_custom_x(
    nodes: &[RenderNode],
    config: &Config,
    available_width: Option<usize>,
) -> Vec<String> {
    let settings = Settings::resolve(config);
    let rows = build_rows(nodes, &settings, config);
    let top_title = top_title(nodes);
    let width = compute_width(&rows, &settings, &top_title, available_width);
    render_lines(&rows, &settings, &top_title, width)
}

fn top_title(nodes: &[RenderNode]) -> String {
    nodes
        .iter()
        .find_map(|n| {
            if let RenderNode::Group { title, .. } = n {
                Some(title.clone())
            } else {
                None
            }
        })
        .unwrap_or_default()
}

fn render_lines(rows: &[Row], settings: &Settings, top_title: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    if !settings.top_tpl.is_empty() {
        lines.push(render_template(
            &settings.top_tpl,
            top_title,
            &settings.fill,
            width,
        ));
    }
    for l in &settings.cx.header_lines {
        if !l.is_empty() {
            lines.push(render_template(l, "", &settings.fill, width));
        }
    }
    let pad = " ".repeat(settings.padding);
    for row in rows {
        match row {
            Row::Line(s) => {
                let content = format!("{}{}{}{}", settings.left, pad, s, pad);
                let extra =
                    width.saturating_sub(visual_len(&content) + visual_len(&settings.right));
                lines.push(format!(
                    "{}{}{}",
                    content,
                    " ".repeat(extra),
                    settings.right
                ));
            }
            Row::Template { tpl, title } => {
                lines.push(render_template(tpl, title, &settings.fill, width));
            }
        }
    }
    for l in &settings.cx.footer_lines {
        if !l.is_empty() {
            lines.push(render_template(l, "", &settings.fill, width));
        }
    }
    if !settings.bottom_tpl.is_empty() {
        lines.push(render_template(
            &settings.bottom_tpl,
            "",
            &settings.fill,
            width,
        ));
    }
    lines
}
