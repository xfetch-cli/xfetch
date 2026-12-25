use std::io::IsTerminal;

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
