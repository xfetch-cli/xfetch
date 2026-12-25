use crate::config::Config;
use crate::ui::nodes::RenderNode;
use crate::ui::renders::display_key;

pub fn render_minimal(nodes: &[RenderNode], config: &Config) -> Vec<String> {
    let mut lines = Vec::new();
    for node in nodes {
        match node {
            RenderNode::Line { key, value, .. } => {
                let label = display_key(key, config);
                if label.is_empty() {
                    lines.push(value.clone());
                } else {
                    let k = match config.key_width {
                        Some(w) => format!("{:width$}", label, width = w),
                        None => label,
                    };
                    lines.push(format!("{}: {}", k, value));
                }
            }
            RenderNode::Group { title, children } => {
                lines.push(format!("-- {} --", title));
                for child in children {
                    if let RenderNode::Line { key, value, .. } = child {
                        let label = display_key(key, config);
                        if label.is_empty() {
                            lines.push(value.clone());
                        } else {
                            let k = match config.key_width {
                                Some(w) => format!("{:width$}", label, width = w),
                                None => label,
                            };
                            lines.push(format!("{}: {}", k, value));
                        }
                    }
                }
            }
        }
    }
    lines
}
