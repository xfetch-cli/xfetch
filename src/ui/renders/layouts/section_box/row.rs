use crate::config::Config;
use crate::ui::renders::{format_line, get_color_code};

pub(super) fn render_section_row(
    key: &str,
    value: &str,
    icon: &str,
    config: &Config,
    indent: usize,
) -> String {
    if icon.is_empty() && key.is_empty() {
        value.to_string()
    } else if icon.is_empty() && key.starts_with("plugin:") {
        let color_code = get_color_code(key, config);
        format!("\x1b[{}m{}\x1b[0m", color_code, value)
    } else if icon.is_empty() {
        let color_code = get_color_code(key, config);
        format!(
            "\x1b[{}m{:indent$}\x1b[0m{}",
            color_code,
            "",
            value,
            indent = indent
        )
    } else {
        format_line(key, value, icon, config)
    }
}
