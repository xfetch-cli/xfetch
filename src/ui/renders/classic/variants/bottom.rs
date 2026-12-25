use super::separators::LINE_SEPARATOR;
use crate::config::Config;
use crate::ui::renders::format_line;

const BOTTOM_LINE_COLOR: &str = "37";

pub(super) fn render_bottom_line(
    flat_items: Vec<(String, String, String)>,
    config: &Config,
) -> Vec<String> {
    let mut lines = Vec::new();
    for (key, val, icon) in flat_items {
        lines.push(format_line(&key, &val, &icon, config));
    }
    lines.push(format!(
        "\x1b[{}m{}\x1b[0m",
        BOTTOM_LINE_COLOR, LINE_SEPARATOR
    ));
    lines
}
