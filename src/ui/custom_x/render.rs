use super::template::{CustomXWidth, render_template, visual_len};
use crate::config::Config;
use crate::ui::nodes::RenderNode;
use crate::ui::renders::format_line;

enum Row {
    Line(String),
    Template { tpl: String, title: String },
}

struct GroupCtx<'a> {
    title_tpl: &'a str,
    divider_tpl: &'a str,
    between: &'a str,
    module_top_tpl: &'a str,
    module_bottom_tpl: &'a str,
    config: &'a Config,
}

fn append_group_rows(
    rows: &mut Vec<Row>,
    title: &str,
    children: &[RenderNode],
    ctx: &GroupCtx,
    last_was_divider: &mut bool,
) {
    if !rows.is_empty() && !*last_was_divider && !ctx.divider_tpl.is_empty() {
        rows.push(Row::Template {
            tpl: ctx.divider_tpl.to_string(),
            title: String::new(),
        });
        *last_was_divider = true;
    }
    if !ctx.title_tpl.is_empty() {
        rows.push(Row::Template {
            tpl: ctx.title_tpl.to_string(),
            title: title.to_string(),
        });
        *last_was_divider = false;
    }
    for child in children {
        match child {
            RenderNode::Group {
                title,
                children: inner,
            } => {
                append_group_rows(rows, title, inner, ctx, last_was_divider);
            }
            RenderNode::Line { key, value, icon } => {
                if !ctx.module_top_tpl.is_empty() {
                    rows.push(Row::Template {
                        tpl: ctx.module_top_tpl.to_string(),
                        title: String::new(),
                    });
                }
                rows.push(Row::Line(format_line(key, value, icon, ctx.config)));
                if !ctx.module_bottom_tpl.is_empty() {
                    rows.push(Row::Template {
                        tpl: ctx.module_bottom_tpl.to_string(),
                        title: String::new(),
                    });
                    *last_was_divider = true;
                } else {
                    *last_was_divider = false;
                }
                if ctx.between == "modules" && !ctx.divider_tpl.is_empty() {
                    rows.push(Row::Template {
                        tpl: ctx.divider_tpl.to_string(),
                        title: String::new(),
                    });
                    *last_was_divider = true;
                }
            }
        }
    }
}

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
    let cx = config.custom_x.clone().unwrap_or_default();
    let left = cx.left.clone().unwrap_or_default();
    let right = cx.right.clone().unwrap_or_default();
    let fill = cx.fill.clone().unwrap_or_else(|| "─".to_string());
    let padding = cx.padding.unwrap_or(1);
    let title_tpl = cx.group_title.clone().unwrap_or_default();
    let divider_tpl = cx.divider.clone().unwrap_or_default();
    let module_top_tpl = cx.module_top.clone().unwrap_or_default();
    let module_bottom_tpl = cx.module_bottom.clone().unwrap_or_default();
    let between = cx
        .divider_between
        .clone()
        .unwrap_or_else(|| "groups".to_string());
    let top_tpl = cx
        .top
        .clone()
        .unwrap_or_else(|| "╭─ {title}{fill}╮".to_string());
    let bottom_tpl = cx.bottom.clone().unwrap_or_else(|| "╰{fill}╯".to_string());

    let mut rows: Vec<Row> = Vec::new();
    let mut last_was_divider = false;
    let ctx = GroupCtx {
        title_tpl: &title_tpl,
        divider_tpl: &divider_tpl,
        between: &between,
        module_top_tpl: &module_top_tpl,
        module_bottom_tpl: &module_bottom_tpl,
        config,
    };

    for node in nodes {
        match node {
            RenderNode::Group { title, children } => {
                append_group_rows(&mut rows, title, children, &ctx, &mut last_was_divider);
            }
            RenderNode::Line { key, value, icon } => {
                if !module_top_tpl.is_empty() {
                    rows.push(Row::Template {
                        tpl: module_top_tpl.to_string(),
                        title: String::new(),
                    });
                }
                rows.push(Row::Line(format_line(key, value, icon, config)));
                if !module_bottom_tpl.is_empty() {
                    rows.push(Row::Template {
                        tpl: module_bottom_tpl.to_string(),
                        title: String::new(),
                    });
                    last_was_divider = true;
                } else {
                    last_was_divider = false;
                }
            }
        }
    }

    let top_title = nodes
        .iter()
        .find_map(|n| {
            if let RenderNode::Group { title, .. } = n {
                Some(title.clone())
            } else {
                None
            }
        })
        .unwrap_or_default();

    let side_len = visual_len(&left) + visual_len(&right) + padding * 2;
    let mut width = 0usize;
    for l in &cx.header_lines {
        width = width.max(visual_len(&render_template(l, "", "", 0)));
    }
    for l in &cx.footer_lines {
        width = width.max(visual_len(&render_template(l, "", "", 0)));
    }
    for row in &rows {
        match row {
            Row::Line(s) => width = width.max(visual_len(s) + side_len),
            Row::Template { tpl, title } => {
                width = width.max(visual_len(&render_template(tpl, title, "", 0)))
            }
        }
    }
    width = width.max(visual_len(&render_template(&top_tpl, &top_title, "", 0)));
    width = width.max(visual_len(&render_template(&bottom_tpl, "", "", 0)));

    let stretch = match &cx.width {
        Some(CustomXWidth::Fixed(n)) => Some(*n),
        Some(CustomXWidth::Mode(m)) if m == "full" => {
            available_width.map(|w| w.saturating_sub(cx.full_margin.unwrap_or(2)))
        }
        _ => None,
    };
    if let Some(w) = stretch {
        width = width.max(w);
    }

    let mut lines = Vec::new();
    if !top_tpl.is_empty() {
        lines.push(render_template(&top_tpl, &top_title, &fill, width));
    }
    for l in &cx.header_lines {
        if !l.is_empty() {
            lines.push(render_template(l, "", &fill, width));
        }
    }
    let pad = " ".repeat(padding);
    for row in &rows {
        match row {
            Row::Line(s) => {
                let content = format!("{}{}{}{}", left, pad, s, pad);
                let extra = width.saturating_sub(visual_len(&content) + visual_len(&right));
                lines.push(format!("{}{}{}", content, " ".repeat(extra), right));
            }
            Row::Template { tpl, title } => {
                lines.push(render_template(tpl, title, &fill, width));
            }
        }
    }
    for l in &cx.footer_lines {
        if !l.is_empty() {
            lines.push(render_template(l, "", &fill, width));
        }
    }
    if !bottom_tpl.is_empty() {
        lines.push(render_template(&bottom_tpl, "", &fill, width));
    }

    lines
}
