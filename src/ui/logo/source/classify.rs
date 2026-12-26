use crate::config::Config;

const IMAGE_EXTENSIONS: [&str; 3] = [".png", ".jpg", ".jpeg"];

/// SVG is not decodable by the `image` crate. It is still recognized so the
/// raw XML is never printed as ASCII art; it renders no logo, as before.
pub(crate) fn is_svg_file(path: &str) -> bool {
    path.to_ascii_lowercase().ends_with(".svg")
}

pub(crate) fn is_image_file(path: &str) -> bool {
    IMAGE_EXTENSIONS.iter().any(|ext| path.ends_with(ext))
}

pub(crate) fn auto_logo_width() -> u32 {
    let term_width = crate::ui::terminal_size()
        .map(|(w, _)| w as u32)
        .unwrap_or(80);
    let w = if term_width < 60 {
        (term_width as f32 * 0.20) as u32
    } else {
        (term_width as f32 * 0.28) as u32
    };
    w.clamp(12, 42)
}

pub(in crate::ui::logo) fn is_kitty() -> bool {
    std::env::var("KITTY_WINDOW_ID").is_ok()
}

pub(crate) fn is_image_logo(config: &Config) -> bool {
    config
        .logo_path
        .as_deref()
        .is_some_and(|path| match config.logo_type.as_deref() {
            Some("ascii") => false,
            Some("image") => true,
            _ => is_image_file(path) || is_svg_file(path),
        })
}

/// Width, in terminal cells, that the image backend will actually print. Both
/// `viuer` and the native Kitty path only downscale, so a source narrower than
/// the requested width keeps its original width; when a height is also
/// configured the resize is exact.
pub(crate) fn printed_image_width(
    source_width: u32,
    requested: u32,
    logo_height: Option<u32>,
) -> u32 {
    if logo_height.is_some() {
        requested
    } else {
        source_width.min(requested)
    }
}
