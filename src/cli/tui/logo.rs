//! Pure loading and raster preview of the logo configured by the user.
//!
//! Unlike `ui::logo::load_logo`, this never falls back to the distro logo and
//! never prints to stdout. Images are converted to ANSI truecolor half-blocks
//! so they can be composed inside a TUI pane on Linux, macOS and Windows.

use crate::config::Config;
use crate::ui::{color_sgr, expand_path};
use console::strip_ansi_codes;
use image::{DynamicImage, GenericImageView, RgbaImage};
use std::fs;
use std::path::{Path, PathBuf};

const IMAGE_EXTENSIONS: &[&str] = &["png", "jpg", "jpeg"];

pub(crate) enum ConfiguredLogo {
    Ascii { lines: Vec<String>, width: usize },
    Image(PathBuf),
    UnsupportedSvg(PathBuf),
}

pub(crate) fn load(config: &Config) -> Option<ConfiguredLogo> {
    if let Some(path) = &config.logo_path {
        let path_buf = expand_path(path);
        if is_image(config, path) {
            if path.to_ascii_lowercase().ends_with(".svg") {
                return Some(ConfiguredLogo::UnsupportedSvg(path_buf));
            }
            return Some(ConfiguredLogo::Image(path_buf));
        }
        return read_ascii(&path_buf, config).map(|lines| {
            let width = lines
                .iter()
                .map(|line| visible_width(line))
                .max()
                .unwrap_or(0);
            ConfiguredLogo::Ascii { lines, width }
        });
    }
    if let Some(path) = &config.ascii {
        let path_buf = expand_path(path);
        return read_ascii(&path_buf, config).map(|lines| {
            let width = lines
                .iter()
                .map(|line| visible_width(line))
                .max()
                .unwrap_or(0);
            ConfiguredLogo::Ascii { lines, width }
        });
    }
    None
}

fn is_image(config: &Config, path: &str) -> bool {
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

fn read_ascii(path: &Path, config: &Config) -> Option<Vec<String>> {
    let content = fs::read_to_string(path).ok()?;
    let mut lines: Vec<String> = content
        .lines()
        .map(|line| line.trim_end().to_string())
        .collect();
    if let Some(pad) = config.logo_padding
        && pad > 0
    {
        let padding = " ".repeat(pad);
        for line in &mut lines {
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
            for line in &mut lines {
                *line = format!("\x1b[{code}m{line}\x1b[0m");
            }
        }
    }
    Some(lines)
}

pub(crate) fn image_lines(path: &Path, max_cols: usize, max_rows: usize) -> Option<Vec<String>> {
    if max_cols == 0 || max_rows == 0 {
        return None;
    }
    let image = image::open(path).ok()?;
    Some(image_to_lines(&image, max_cols, max_rows))
}

pub(crate) fn image_to_lines(
    image: &DynamicImage,
    max_cols: usize,
    max_rows: usize,
) -> Vec<String> {
    let (src_w, src_h) = image.dimensions();
    if src_w == 0 || src_h == 0 || max_cols == 0 || max_rows == 0 {
        return Vec::new();
    }
    let pixel_rows = max_rows.saturating_mul(2).max(1) as u32;
    let cols = max_cols.max(1) as u32;
    let scale_w = cols as f32 / src_w as f32;
    let scale_h = pixel_rows as f32 / src_h as f32;
    let scale = scale_w.min(scale_h).min(1.0);
    let dst_w = ((src_w as f32 * scale).round() as u32).clamp(1, cols);
    let dst_h = ((src_h as f32 * scale).round() as u32).clamp(1, pixel_rows);
    let image = image
        .resize_exact(dst_w, dst_h, image::imageops::FilterType::Triangle)
        .to_rgba8();
    rgba_to_half_blocks(&image)
}

fn rgba_to_half_blocks(image: &RgbaImage) -> Vec<String> {
    let (width, height) = image.dimensions();
    let mut lines = Vec::with_capacity(height.div_ceil(2) as usize);
    for y in (0..height).step_by(2) {
        let mut line = String::new();
        for x in 0..width {
            let top = composite(image.get_pixel(x, y));
            let bottom = if y + 1 < height {
                composite(image.get_pixel(x, y + 1))
            } else {
                top
            };
            line.push_str(&format!(
                "\x1b[38;2;{};{};{}m\x1b[48;2;{};{};{}m▀",
                top[0], top[1], top[2], bottom[0], bottom[1], bottom[2]
            ));
        }
        line.push_str("\x1b[0m");
        lines.push(line);
    }
    lines
}

fn composite(pixel: &image::Rgba<u8>) -> [u8; 3] {
    let alpha = pixel[3] as u16;
    let blend = |channel: u8| ((channel as u16 * alpha + 127) / 255) as u8;
    [blend(pixel[0]), blend(pixel[1]), blend(pixel[2])]
}

fn visible_width(line: &str) -> usize {
    console::measure_text_width(&strip_ansi_codes(line))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    #[test]
    fn no_logo_when_nothing_is_configured() {
        assert!(load(&Config::default()).is_none());
    }

    #[test]
    fn ascii_is_only_the_configured_file() {
        let dir = std::env::temp_dir().join(format!("xfetch-tui-logo-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("logo.txt");
        fs::write(&path, "abc\n").unwrap();
        let config = Config {
            ascii: Some(path.display().to_string()),
            ..Config::default()
        };
        match load(&config) {
            Some(ConfiguredLogo::Ascii { lines, .. }) => assert_eq!(lines, vec!["abc"]),
            _ => panic!("expected ascii logo"),
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn half_blocks_put_top_and_bottom_colors_in_one_cell() {
        let mut image = RgbaImage::new(1, 2);
        image.put_pixel(0, 0, Rgba([255, 0, 0, 255]));
        image.put_pixel(0, 1, Rgba([0, 0, 255, 255]));
        let lines = rgba_to_half_blocks(&image);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains("38;2;255;0;0"));
        assert!(lines[0].contains("48;2;0;0;255"));
        assert!(lines[0].contains('▀'));
    }

    #[test]
    fn transparent_pixels_composite_over_black() {
        let image = RgbaImage::from_pixel(1, 1, Rgba([255, 255, 255, 0]));
        assert_eq!(composite(image.get_pixel(0, 0)), [0, 0, 0]);
    }
}
