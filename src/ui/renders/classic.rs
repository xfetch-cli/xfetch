use super::RenderNode;
use super::{
    BOX_PADDING, SECTION_COLOR, display_key, flatten_nodes, format_line, format_line_content,
    get_color_code,
};
use crate::config::Config;
use console::strip_ansi_codes;

const PACMAN_GREEN: &str = "32";
const PACMAN_COLORS: [&str; 5] = ["33", "31", "35", "36", "33"];
const PACMAN_WHITE: &str = "37";
const LINE_SEPARATOR: &str = "──────────────────────────────";
const DOTS_SEPARATOR: &str = "..............................";
const SEPARATOR_COLOR: &str = "90";
const BOTTOM_LINE_COLOR: &str = "37";
const DEFAULT_FOOTER: &str = "X";

pub fn render_classic(nodes: &[RenderNode], config: &Config) -> Vec<String> {
    let mut lines = Vec::new();
    for node in nodes {
        match node {
            RenderNode::Line { key, value, icon } => {
                if icon.is_empty() && key.starts_with("plugin:") {
                    let color_code = get_color_code(key, config);
                    lines.push(format!(
                        "\x1b[{}m│\x1b[0m \x1b[{}m{}\x1b[0m",
                        SECTION_COLOR, color_code, value
                    ));
                } else if icon.is_empty() {
                    lines.push(format!("\x1b[{}m│\x1b[0m {}", SECTION_COLOR, value));
                } else {
                    lines.push(format_line(key, value, icon, config));
                }
            }
            RenderNode::Group { title, children } => {
                lines.push(format!("-- {} --", title));
                for child in children {
                    if let RenderNode::Line { key, value, icon } = child {
                        lines.push(format_line(key, value, icon, config));
                    }
                }
            }
        }
    }
    lines
}

pub fn render_classic_variants(
    nodes: &[RenderNode],
    config: &Config,
    variant: &str,
) -> Vec<String> {
    let mut lines = Vec::new();
    let flat_items = flatten_nodes(nodes);

    match variant {
        "box" => {
            let max_len = flat_items
                .iter()
                .map(|(k, v, i)| {
                    let content = format_line_content(k, v, i, config);
                    console::measure_text_width(&strip_ansi_codes(&content))
                })
                .max()
                .unwrap_or(0);

            let border_len = max_len + BOX_PADDING;
            lines.push(format!("╭{}╮", "─".repeat(border_len)));

            for (key, val, icon) in flat_items {
                let content = format_line_content(&key, &val, &icon, config);
                let visual_len = console::measure_text_width(&strip_ansi_codes(&content));
                let padding = max_len - visual_len;
                lines.push(format!("│ {} {}│", content, " ".repeat(padding)));
            }
            lines.push(format!("╰{}╯", "─".repeat(border_len)));
        }
        "pacman" => {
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
        }
        "line" | "dots" => {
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
        }
        "bottom_line" => {
            for (key, val, icon) in flat_items {
                lines.push(format_line(&key, &val, &icon, config));
            }
            lines.push(format!(
                "\x1b[{}m{}\x1b[0m",
                BOTTOM_LINE_COLOR, LINE_SEPARATOR
            ));
        }
        _ => return render_classic(nodes, config),
    }
    lines
}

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
