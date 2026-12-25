use super::super::{SECTION_COLOR, display_key, format_line, get_color_code};
use super::prefix_width;
use crate::config::Config;
use crate::ui::nodes::RenderNode;

pub fn render_section(nodes: &[RenderNode], config: &Config) -> Vec<String> {
    let mut lines = Vec::new();

    for node in nodes {
        match node {
            RenderNode::Group { title, children } => {
                let header = format!(
                    "\x1b[{}m──────\x1b[0m \x1b[1m{}\x1b[0m \x1b[{}m──────\x1b[0m",
                    SECTION_COLOR, title, SECTION_COLOR
                );
                lines.push(header);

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
                    if let RenderNode::Line { key, value, icon } = child {
                        if icon.is_empty() && key.is_empty() {
                            lines.push(format!("\x1b[{}m│\x1b[0m {}", SECTION_COLOR, value));
                        } else if icon.is_empty() && key.starts_with("plugin:") {
                            let color_code = get_color_code(key, config);
                            lines.push(format!(
                                "\x1b[{}m│\x1b[0m \x1b[{}m{}\x1b[0m",
                                SECTION_COLOR, color_code, value
                            ));
                        } else if icon.is_empty() {
                            let color_code = get_color_code(key, config);
                            lines.push(format!(
                                "\x1b[{}m│\x1b[0m \x1b[{}m{:indent$}{}\x1b[0m",
                                SECTION_COLOR,
                                color_code,
                                "",
                                value,
                                indent = indent
                            ));
                        } else {
                            let key_color = get_color_code(key, config);
                            let label = display_key(key, config);
                            if label.is_empty() {
                                lines.push(format!(
                                    "\x1b[{}m│\x1b[0m \x1b[{}m{} {}\x1b[0m",
                                    SECTION_COLOR, key_color, icon, value
                                ));
                            } else {
                                let key_display = match config.key_width {
                                    Some(w) => format!("{:width$}:", label, width = w),
                                    None => format!("{}:", label),
                                };
                                lines.push(format!(
                                    "\x1b[{}m│\x1b[0m \x1b[{}m{} {}\x1b[0m {}",
                                    SECTION_COLOR, key_color, icon, key_display, value
                                ));
                            }
                        }
                    }
                }
                lines.push("".to_string());
            }
            RenderNode::Line { key, value, icon } => {
                if icon.is_empty() && key.is_empty() {
                    lines.push(format!("\x1b[{}m│\x1b[0m {}", SECTION_COLOR, value));
                } else if icon.is_empty() {
                    let color_code = get_color_code(key, config);
                    lines.push(format!(
                        "\x1b[{}m│\x1b[0m \x1b[{}m{}\x1b[0m",
                        SECTION_COLOR, color_code, value
                    ));
                } else {
                    lines.push(format_line(key, value, icon, config));
                }
            }
        }
    }
    lines
}
