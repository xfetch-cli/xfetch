//! ASCII logo loading and color/padding styling.

use crate::config::Config;
use crate::ui::color_sgr;
use console::strip_ansi_codes;
use std::fs;
use std::path::Path;

use super::load::ConfiguredLogo;

const IMAGE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg"];

pub(super) fn ascii_logo(lines: Vec<String>) -> ConfiguredLogo {
    let width = lines
        .iter()
        .map(|line| visible_width(line))
        .max()
        .unwrap_or(0);
    ConfiguredLogo::Ascii { lines, width }
}

pub(super) fn is_image(config: &Config, path: &str) -> bool {
    match config.logo_type.as_deref() {
        Some("ascii") => false,
        Some("image") => true,
        _ => {
            let lower = path.to_ascii_lowercase();
            lower.ends_with(".svg")
                || IMAGE_EXTENSIONS
                    .iter()
                    .any(|extension| lower.ends_with(&format!(".{extension}")))
        }
    }
}

pub(super) fn read_ascii(path: &Path, config: &Config) -> Option<Vec<String>> {
    let content = fs::read_to_string(path).ok()?;
    let mut lines: Vec<String> = content
        .lines()
        .map(|line| line.trim_end().to_string())
        .collect();
    style_lines(&mut lines, config);
    Some(lines)
}

pub(super) fn style_lines(lines: &mut [String], config: &Config) {
    if let Some(pad) = config.logo_padding
        && pad > 0
    {
        let padding = " ".repeat(pad);
        for line in lines.iter_mut() {
            *line = format!("{padding}{line}");
        }
    }
    if config.show_colors && !config.no_color {
        if let Some(colors) = config
            .logo_colors
            .as_ref()
            .filter(|colors| !colors.is_empty())
        {
            for (row, line) in lines.iter_mut().enumerate() {
                let code = color_sgr(&colors[row % colors.len()]);
                *line = format!("\x1b[{code}m{line}\x1b[0m");
            }
        } else if let Some(color) = &config.logo_color {
            let code = color_sgr(color);
            for line in lines.iter_mut() {
                *line = format!("\x1b[{code}m{line}\x1b[0m");
            }
        }
    }
}

fn visible_width(line: &str) -> usize {
    console::measure_text_width(&strip_ansi_codes(line))
}
