use super::super::raster::{composite, rgba_to_half_blocks};
use image::{Rgba, RgbaImage};

// Half blocks put top and bottom colors in one cell.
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

// Transparent pixels composite over black.
#[test]
fn transparent_pixels_composite_over_black() {
    let image = RgbaImage::from_pixel(1, 1, Rgba([255, 255, 255, 0]));
    assert_eq!(composite(image.get_pixel(0, 0)), [0, 0, 0]);
}
