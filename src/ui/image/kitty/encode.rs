use base64::Engine as _;
use image::DynamicImage;

pub(crate) const CHUNK_LEN: usize = 4096;

/// Encodes the image as Kitty graphics protocol escapes: raw RGBA chunks of at
/// most [`CHUNK_LEN`] base64 characters, displayed at the current cell.
pub(crate) fn kitty_sequences(img: &DynamicImage, cols: u32, rows: u32) -> Vec<u8> {
    let rgba = img.to_rgba8();
    let encoded = base64::engine::general_purpose::STANDARD.encode(rgba.as_raw());
    let mut chunks = encoded.as_bytes().chunks(CHUNK_LEN).peekable();
    let mut out = Vec::with_capacity(encoded.len() + 128);

    if let Some(first) = chunks.next() {
        let more = u8::from(chunks.peek().is_some());
        let header = format!(
            "\x1b_Gf=32,a=T,t=d,s={},v={},c={},r={},m={};",
            img.width(),
            img.height(),
            cols,
            rows,
            more
        );
        out.extend_from_slice(header.as_bytes());
        out.extend_from_slice(first);
        out.extend_from_slice(b"\x1b\\");
    }

    while let Some(chunk) = chunks.next() {
        let more = u8::from(chunks.peek().is_some());
        out.extend_from_slice(format!("\x1b_Gm={};", more).as_bytes());
        out.extend_from_slice(chunk);
        out.extend_from_slice(b"\x1b\\");
    }

    out
}
