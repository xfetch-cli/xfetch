//! Raster preview conversion to ANSI truecolor half-blocks.

use image::{DynamicImage, GenericImageView, RgbaImage};
use std::path::Path;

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

pub(super) fn rgba_to_half_blocks(image: &RgbaImage) -> Vec<String> {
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

pub(super) fn composite(pixel: &image::Rgba<u8>) -> [u8; 3] {
    let alpha = pixel[3] as u16;
    let blend = |channel: u8| ((channel as u16 * alpha + 127) / 255) as u8;
    [blend(pixel[0]), blend(pixel[1]), blend(pixel[2])]
}
