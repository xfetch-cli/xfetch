use crate::config::Config;
use crate::ui::renders::format_line;

pub(super) const LINE_SEPARATOR: &str = "──────────────────────────────";
const DOTS_SEPARATOR: &str = "..............................";
const SEPARATOR_COLOR: &str = "90";

pub(super) fn render_separators(
    flat_items: Vec<(String, String, String)>,
    config: &Config,
    variant: &str,
) -> Vec<String> {
    let mut lines = Vec::new();
    for (idx, (key, val, icon)) in flat_items.iter().enumerate() {
        lines.push(format_line(key, val, icon, config));
        if (idx + 1) % 3 == 0 && idx != flat_items.len() - 1 {
            let sep = if variant == "line" {
                LINE_SEPARATOR
            } else {
                DOTS_SEPARATOR
            };
            lines.push(format!("\x1b[{}m{}\x1b[0m", SEPARATOR_COLOR, sep));
        }
    }
    lines
}
