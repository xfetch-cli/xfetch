use super::super::kitty::write_inline;
use super::temp::write_temp_rgba_in;
use base64::Engine as _;
use image::DynamicImage;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

/// Sends the image path instead of the pixels. Any failure while creating or
/// writing the temp file falls back to the inline transport so the logo still
/// renders; Kitty reads and deletes the file once the escape is received.
pub(in crate::ui::image) fn write_file_transfer<W: Write>(
    out: &mut W,
    img: &DynamicImage,
    cols: u32,
    rows: u32,
) -> io::Result<()> {
    write_file_transfer_in(out, img, cols, rows, &std::env::temp_dir())
}

pub(crate) fn write_file_transfer_in<W: Write>(
    out: &mut W,
    img: &DynamicImage,
    cols: u32,
    rows: u32,
    dir: &Path,
) -> io::Result<()> {
    let rgba = img.to_rgba8();
    match write_temp_rgba_in(dir, rgba.as_raw()) {
        Ok(path) => {
            let result = out.write_all(&kitty_file_sequence(&path, img, cols, rows));
            if result.is_err() {
                let _ = fs::remove_file(&path);
            }
            result
        }
        Err(_) => write_inline(out, img, cols, rows),
    }
}

pub(crate) fn kitty_file_sequence(
    path: &Path,
    img: &DynamicImage,
    cols: u32,
    rows: u32,
) -> Vec<u8> {
    let encoded =
        base64::engine::general_purpose::STANDARD.encode(path.to_string_lossy().as_bytes());
    format!(
        "\x1b_Gf=32,a=T,t=t,s={},v={},c={},r={};{}\x1b\\",
        img.width(),
        img.height(),
        cols,
        rows,
        encoded
    )
    .into_bytes()
}
