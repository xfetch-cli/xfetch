use super::super::{SECTION_COLOR, display_key, format_line, get_color_code};
use crate::config::Config;
use crate::ui::nodes::RenderNode;

const DEFAULT_TREE_ICON: &str = "";
const TREE_LAST_PREFIX: &str = "└──";
const TREE_CHILD_PREFIX: &str = "├──";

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
