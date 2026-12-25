use super::super::{print, style};
use super::classify::{is_image_file, is_svg_file};
use crate::config::Config;
use crate::ui::x::{expand_path, get_default_ascii};
use console::strip_ansi_codes;

pub fn get_logo_data(config: &Config) -> (Vec<String>, bool, usize, usize) {
    load_logo(config, None)
}

/// Loads the logo for the right layout, placing an image flush against the
/// terminal's right edge.
pub(crate) fn get_logo_data_right(
    config: &Config,
    term_width: usize,
) -> (Vec<String>, bool, usize, usize) {
    load_logo(config, Some(term_width))
}

fn load_logo(
    config: &Config,
    right_term_width: Option<usize>,
) -> (Vec<String>, bool, usize, usize) {
    let mut ascii_lines: Vec<String> = Vec::new();
    let mut image_printed = false;
    let mut ascii_width = 0;
    let mut image_height = 0;

    if let Some(path_str) = &config.logo_path {
        let path = expand_path(path_str);
        let treat_as_image = match config.logo_type.as_deref() {
            Some("ascii") => false,
            Some("image") => true,
            _ => is_image_file(path_str) || is_svg_file(path_str),
        };
        if treat_as_image {
            if let Some((width, height)) = print::print_image(&path, config, right_term_width) {
                image_printed = true;
                ascii_width = width as usize;
                image_height = height as usize;
            }
        } else if let Ok(content) = std::fs::read_to_string(&path) {
            for line in content.lines() {
                ascii_lines.push(line.to_string());
            }
        }
    } else if let Some(path_str) = &config.ascii {
        let path = expand_path(path_str);
        if let Ok(content) = std::fs::read_to_string(&path) {
            for line in content.lines() {
                ascii_lines.push(line.to_string());
            }
        }
    } else {
        let default_art = get_default_ascii();
        for line in default_art.lines() {
            ascii_lines.push(line.to_string());
        }
    }

    if !image_printed && !ascii_lines.is_empty() {
        style::style_ascii_lines(&mut ascii_lines, config);
        ascii_width = ascii_lines
            .iter()
            .map(|l| console::measure_text_width(&strip_ansi_codes(l)))
            .max()
            .unwrap_or(0);
    }
    (ascii_lines, image_printed, ascii_width, image_height)
}
