use super::group::append_group_rows;
use super::row::{GroupCtx, Row};
use super::settings::Settings;
use crate::config::Config;
use crate::ui::nodes::RenderNode;
use crate::ui::renders::format_line;

pub(super) fn build_rows(nodes: &[RenderNode], settings: &Settings, config: &Config) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    let mut last_was_divider = false;
    let ctx = GroupCtx {
        title_tpl: &settings.title_tpl,
        divider_tpl: &settings.divider_tpl,
        between: &settings.between,
        module_top_tpl: &settings.module_top_tpl,
        module_bottom_tpl: &settings.module_bottom_tpl,
        config,
    };

    for node in nodes {
        match node {
            RenderNode::Group { title, children } => {
                append_group_rows(&mut rows, title, children, &ctx, &mut last_was_divider);
            }
            RenderNode::Line { key, value, icon } => {
                if !settings.module_top_tpl.is_empty() {
                    rows.push(Row::Template {
                        tpl: settings.module_top_tpl.clone(),
                        title: String::new(),
                    });
                }
                rows.push(Row::Line(format_line(key, value, icon, config)));
                if !settings.module_bottom_tpl.is_empty() {
                    rows.push(Row::Template {
                        tpl: settings.module_bottom_tpl.clone(),
                        title: String::new(),
                    });
                    last_was_divider = true;
                } else {
                    last_was_divider = false;
                }
            }
        }
    }
    rows
}
