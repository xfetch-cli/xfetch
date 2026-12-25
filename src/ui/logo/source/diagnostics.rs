use super::classify::{auto_logo_width, is_image_logo, printed_image_width};
use crate::config::Config;
use crate::ui::x::{expand_path, get_default_ascii};
use console::strip_ansi_codes;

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
