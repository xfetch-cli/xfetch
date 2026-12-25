use super::get_color_code;
use crate::config::Config;
use crate::ui::nodes::RenderNode;

pub const SECTION_COLOR: &str = "38;5;240";
pub const BOX_PADDING: usize = 2;
pub const BORDER_COLOR: &str = "38;5;2";

pub fn flatten_nodes(nodes: &[RenderNode]) -> Vec<(String, String, String)> {
    let mut items = Vec::new();
    for node in nodes {
        match node {
            RenderNode::Line { key, value, icon } => {
                items.push((key.clone(), value.clone(), icon.clone()))
            }
            RenderNode::Group { children, .. } => {
                let mut child_items = flatten_nodes(children);
                items.append(&mut child_items);
            }
        }
    }
    items
}

/// The key label shown for a module: the `labels` config entry when present
/// (an empty string hides the key), the module name otherwise. Colors keep
/// using the raw key, so renaming a label never breaks its color.
pub fn display_key(key: &str, config: &Config) -> String {
    config
        .labels
        .get(key)
        .cloned()
        .unwrap_or_else(|| key.to_string())
}

pub fn format_line(key: &str, value: &str, icon: &str, config: &Config) -> String {
    let color_code = get_color_code(key, config);
    if icon.is_empty() && key.starts_with("plugin:") {
        format!("\x1b[{}m{}\x1b[0m", color_code, value)
    } else if (config.show_keys && !key.is_empty()) || config.labels.contains_key(key) {
        let label = display_key(key, config);
        if label.is_empty() {
            format!("\x1b[{}m{} \x1b[0m{}", color_code, icon, value)
        } else {
            format!(
                "\x1b[{}m{} \x1b[0m\x1b[{}m{}\x1b[0m{}",
                color_code,
                icon,
                color_code,
                format_key(key, config),
                value
            )
        }
    } else {
        format!("\x1b[{}m{} \x1b[0m{}", color_code, icon, value)
    }
}

pub fn format_line_content(key: &str, value: &str, icon: &str, config: &Config) -> String {
    format_line(key, value, icon, config)
}

pub fn format_key(key: &str, config: &Config) -> String {
    let label = display_key(key, config);
    if label.is_empty() {
        return String::new();
    }
    let k = match config.key_width {
        Some(w) => format!("{:width$}", label, width = w),
        None => label,
    };
    format!("{}: ", k)
}
