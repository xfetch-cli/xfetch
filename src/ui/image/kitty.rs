use super::transfer::KittyTransfer;
use base64::Engine as _;
use crossterm::cursor::MoveRight;
use crossterm::execute;
use image::DynamicImage;
use std::io::{self, IsTerminal, Write};

pub(crate) const CHUNK_LEN: usize = 4096;

/// Whether the Kitty graphics protocol can be used without probing the
/// terminal: Kitty is running locally, stdout is a terminal and no terminal
/// multiplexer (which would swallow the graphics escape) sits in between.
pub(crate) fn direct_kitty_available() -> bool {
    std::io::stdout().is_terminal()
        && std::env::var_os("KITTY_WINDOW_ID").is_some()
        && std::env::var_os("TMUX").is_none()
        && std::env::var_os("ZELLIJ").is_none()
        && std::env::var_os("STY").is_none()
}

/// Display size in terminal cells, matching `viuer`'s fit logic so layouts
/// keep the same dimensions: width only scales down and the cell aspect ratio
/// is 2:1 unless an explicit height is configured.
pub(crate) fn cells_for(
    image_width: u32,
    image_height: u32,
    width: u32,
    height: Option<u32>,
) -> (u32, u32) {
    if let Some(rows) = height {
        return (width, rows);
    }
    if image_width <= width {
        return (image_width, (image_height / 2 + image_height % 2).max(1));
    }
    let scaled = (u64::from(image_height) * u64::from(width) / u64::from(image_width)) as u32;
    (width, (scaled / 2).max(1))
}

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

/// Prints `img` at the cursor's current line, offset `x` cells to the right.
/// Returns the size in cells that the terminal will render.
pub(crate) fn print_kitty<W: Write>(
    out: &mut W,
    img: &DynamicImage,
    width: u32,
    height: Option<u32>,
    x: u16,
    transfer: KittyTransfer,
) -> io::Result<(u32, u32)> {
    let (cols, rows) = cells_for(img.width(), img.height(), width, height);
    if x > 0 {
        execute!(out, MoveRight(x))?;
    }
    match transfer {
        KittyTransfer::Inline => write_inline(out, img, cols, rows)?,
        KittyTransfer::File => super::transfer::write_file_transfer(out, img, cols, rows)?,
    }
    out.flush()?;
    Ok((cols, rows))
}

pub(super) fn write_inline<W: Write>(
    out: &mut W,
    img: &DynamicImage,
    cols: u32,
    rows: u32,
) -> io::Result<()> {
    out.write_all(&kitty_sequences(img, cols, rows))
}
