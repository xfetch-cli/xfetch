use super::row::{GroupCtx, Row};
use crate::ui::nodes::RenderNode;
use crate::ui::renders::format_line;

pub(super) fn append_group_rows(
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
