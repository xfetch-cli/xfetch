use super::{print, style};
use crate::config::Config;
use crate::ui::x::{expand_path, get_default_ascii};
use console::strip_ansi_codes;
use crossterm::terminal::size;

const IMAGE_EXTENSIONS: [&str; 3] = [".png", ".jpg", ".jpeg"];

/// SVG is not decodable by the `image` crate. It is still recognized so the
/// raw XML is never printed as ASCII art; it renders no logo, as before.
pub(crate) fn is_svg_file(path: &str) -> bool {
    path.to_ascii_lowercase().ends_with(".svg")
}

pub(crate) fn is_image_file(path: &str) -> bool {
    IMAGE_EXTENSIONS.iter().any(|ext| path.ends_with(ext))
}

pub(crate) fn auto_logo_width() -> u32 {
    let term_width = size().map(|(w, _)| w as u32).unwrap_or(80);
    let w = if term_width < 60 {
        (term_width as f32 * 0.20) as u32
    } else {
        (term_width as f32 * 0.28) as u32
    };
    w.clamp(12, 42)
}

pub(super) fn is_kitty() -> bool {
    std::env::var("KITTY_WINDOW_ID").is_ok()
}

pub(crate) fn is_image_logo(config: &Config) -> bool {
    config
        .logo_path
        .as_deref()
        .is_some_and(|path| match config.logo_type.as_deref() {
            Some("ascii") => false,
            Some("image") => true,
            _ => is_image_file(path) || is_svg_file(path),
        })
}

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

/// Width, in terminal cells, that the image backend will actually print. Both
/// `viuer` and the native Kitty path only downscale, so a source narrower than
/// the requested width keeps its original width; when a height is also
/// configured the resize is exact.
pub(crate) fn printed_image_width(
    source_width: u32,
    requested: u32,
    logo_height: Option<u32>,
) -> u32 {
    if logo_height.is_some() {
        requested
    } else {
        source_width.min(requested)
    }
}

#[derive(Debug, Clone)]
pub(crate) struct LogoDiagnostics {
    pub is_image: bool,
    pub path: Option<String>,
    pub path_exists: bool,
    pub requested_width: Option<u32>,
    pub printed_width: Option<usize>,
    pub ascii_lines: Option<usize>,
    pub gap: usize,
    pub content_width: Option<usize>,
    pub image_x: Option<u16>,
}

pub(crate) fn diagnostics(config: &Config, term_width: usize) -> LogoDiagnostics {
    let is_image = is_image_logo(config);
    let gap = 2 + config.logo_gap.unwrap_or(12) as usize;
    let (path, path_exists) = if let Some(path) = &config.logo_path {
        (Some(path.clone()), expand_path(path).exists())
    } else if let Some(path) = &config.ascii {
        (Some(path.clone()), expand_path(path).exists())
    } else {
        (None, true)
    };
    let requested_width = config.logo_width.unwrap_or_else(auto_logo_width);

    let mut printed_width = None;
    let mut ascii_lines = None;
    if is_image {
        if let Some(path) = &config.logo_path
            && let Ok((width, _height)) = image::image_dimensions(expand_path(path))
        {
            printed_width =
                Some(printed_image_width(width, requested_width, config.logo_height) as usize);
        }
    } else {
        let content = if let Some(path) = &config.logo_path {
            std::fs::read_to_string(expand_path(path)).ok()
        } else if let Some(path) = &config.ascii {
            std::fs::read_to_string(expand_path(path)).ok()
        } else {
            Some(get_default_ascii())
        };
        if let Some(content) = content {
            let lines: Vec<&str> = content.lines().collect();
            let width = lines
                .iter()
                .map(|line| console::measure_text_width(&strip_ansi_codes(line)))
                .max()
                .unwrap_or(0);
            printed_width = Some(width);
            ascii_lines = Some(lines.len());
        }
    }

    let content_width = printed_width.map(|width| term_width.saturating_sub(width + gap));
    let image_x = if is_image {
        printed_width.map(|width| term_width.saturating_sub(width).min(u16::MAX as usize) as u16)
    } else {
        None
    };

    LogoDiagnostics {
        is_image,
        path,
        path_exists,
        requested_width: Some(requested_width),
        printed_width,
        ascii_lines,
        gap,
        content_width,
        image_x,
    }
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
