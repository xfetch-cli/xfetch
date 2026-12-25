use super::group::render_group_box;
use super::row::render_section_row;
use crate::config::Config;
use crate::ui::nodes::RenderNode;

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
