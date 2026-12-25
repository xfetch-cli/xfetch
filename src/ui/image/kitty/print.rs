use super::super::transfer::{KittyTransfer, write_file_transfer};
use super::{cells_for, kitty_sequences};
use crossterm::cursor::MoveRight;
use crossterm::execute;
use image::DynamicImage;
use std::io::{self, Write};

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
        KittyTransfer::File => write_file_transfer(out, img, cols, rows)?,
    }
    out.flush()?;
    Ok((cols, rows))
}

pub(in crate::ui::image) fn write_inline<W: Write>(
    out: &mut W,
    img: &DynamicImage,
    cols: u32,
    rows: u32,
) -> io::Result<()> {
    out.write_all(&kitty_sequences(img, cols, rows))
}
