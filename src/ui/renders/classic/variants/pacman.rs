use crate::config::Config;
use crate::ui::renders::format_line;

const PACMAN_GREEN: &str = "32";
const PACMAN_COLORS: [&str; 5] = ["33", "31", "35", "36", "33"];
const PACMAN_WHITE: &str = "37";
const DEFAULT_FOOTER: &str = "X";

pub(super) fn render_pacman(
    flat_items: Vec<(String, String, String)>,
    config: &Config,
) -> Vec<String> {
    let mut lines = Vec::new();
    let icons = config.header_icons.clone().unwrap_or_default();
    let mut header = format!("\x1b[{}m╭─ \x1b[0m", PACMAN_GREEN);
    for (idx, icon) in icons.iter().enumerate() {
        let color = PACMAN_COLORS[idx % 5];
        header.push_str(&format!("\x1b[{}m{} \x1b[0m", color, icon));
    }
    header.push_str(&format!("\x1b[{}m────────────────╮\x1b[0m", PACMAN_GREEN));
    lines.push(header);

    for (key, val, icon) in flat_items {
        lines.push(format_line(&key, &val, &icon, config));
    }

    let footer_text = config.footer_text.as_deref().unwrap_or(DEFAULT_FOOTER);
    lines.push(format!(
        "\x1b[{}m╰────────── \x1b[{}m{}\x1b[{}m ──────────╯\x1b[0m",
        PACMAN_GREEN, PACMAN_WHITE, footer_text, PACMAN_GREEN
    ));
    lines
}
