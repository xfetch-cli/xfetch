use super::source::{auto_logo_width, is_kitty, printed_image_width};
use crate::config::Config;
use crate::ui::image::{KittyTransfer, direct_kitty_available, print_kitty};
use crossterm::execute;
use std::io::{Write, stdout};
use std::path::Path;
use viuer::{Config as ViuerConfig, Protocol as ViuerProtocol, print as viuer_print};

/// Renders an image logo at the cursor, optionally offset to the terminal's
/// right edge. Returns the printed size in cells when the image decoded and
/// the backend accepted it.
pub(super) fn print_image(
    path: &Path,
    config: &Config,
    right_term_width: Option<usize>,
) -> Option<(u32, u32)> {
    let img_width = config.logo_width.unwrap_or_else(auto_logo_width);
    let use_native = is_kitty() && config.logo_kitty.unwrap_or(true);
    let mut stdout = stdout();

    let _ = execute!(
        stdout,
        crossterm::cursor::SavePosition,
        crossterm::cursor::MoveToColumn(0)
    );

    let mut printed = None;
    if let Ok(img) = image::open(path) {
        let printed_width = printed_image_width(img.width(), img_width, config.logo_height);
        let image_x = right_term_width
            .map(|term_width| {
                term_width
                    .saturating_sub(printed_width as usize)
                    .min(u16::MAX as usize) as u16
            })
            .unwrap_or(0);

        let mut conf = ViuerConfig {
            width: Some(img_width),
            height: config.logo_height,
            absolute_offset: false,
            x: image_x,
            transparent: false,
            use_kitty: false,
            ..Default::default()
        };
        let protocol = conf.resolved_protocol();
        conf.protocol = Some(match protocol {
            ViuerProtocol::SubBlocks => ViuerProtocol::Blocks,
            other => other,
        });

        let use_kitty = use_native && direct_kitty_available();
        let rendered = if use_kitty {
            print_kitty(
                &mut stdout,
                &img,
                img_width,
                config.logo_height,
                image_x,
                KittyTransfer::from_config(config.logo_kitty_transfer.as_deref()),
            )
            .map_err(|_| ())
        } else {
            viuer_print(&img, &conf).map_err(|_| ())
        };

        if let Ok((width, height)) = rendered {
            printed = Some((width, height));
            let _ = stdout.flush();
        }
    }

    let _ = execute!(
        stdout,
        crossterm::cursor::RestorePosition,
        crossterm::cursor::MoveToColumn(0)
    );
    let _ = stdout.flush();
    printed
}
