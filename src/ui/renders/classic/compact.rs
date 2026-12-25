use crate::config::Config;
use crate::ui::nodes::RenderNode;
use crate::ui::renders::get_color_code;

pub fn render_compact(nodes: &[RenderNode], config: &Config) -> Vec<String> {
    let mut lines = Vec::new();
    for node in nodes {
        match node {
            RenderNode::Line { key, value, icon } => {
                if icon.is_empty() && key.starts_with("plugin:") {
                    let color_code = get_color_code(key, config);
                    lines.push(format!("\x1b[{}m{}\x1b[0m", color_code, value));
                } else if icon.is_empty() {
                    lines.push(value.clone());
                } else {
                    let color_code = get_color_code(key, config);
                    lines.push(format!("\x1b[{}m{}\x1b[0m {}", color_code, icon, value));
                }
            }
            RenderNode::Group { children, .. } => {
                for child in children {
                    if let RenderNode::Line { key, value, icon } = child {
                        if icon.is_empty() && key.starts_with("plugin:") {
                            let color_code = get_color_code(key, config);
                            lines.push(format!("\x1b[{}m{}\x1b[0m", color_code, value));
                        } else if icon.is_empty() {
                            lines.push(value.clone());
                        } else {
                            let color_code = get_color_code(key, config);
                            lines.push(format!("\x1b[{}m{}\x1b[0m {}", color_code, icon, value));
                        }
                    }
                }
            }
        }
    }
    lines
}
