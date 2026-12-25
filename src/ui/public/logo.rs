use crate::config::Config;
use crate::ui::{LogoDiagnostics, logo, nodes, renders};

pub(crate) fn logo_diagnostics(config: &Config, term_width: usize) -> LogoDiagnostics {
    logo::diagnostics(config, term_width)
}

/// Renders module nodes as plain `key: value` lines without a logo, icons
/// or colors. Used by `xfetch --share`.
pub(crate) fn render_plain(nodes: &[nodes::RenderNode], config: &Config) -> Vec<String> {
    renders::render_minimal(nodes, config)
}

/// Prints only the configured logo. Used by `xfetch doctor --image`.
pub(crate) fn preview_logo(config: &Config) -> Result<(), String> {
    let term_width = crossterm::terminal::size()
        .map(|(width, _)| width as usize)
        .unwrap_or(80);
    let term_width = if term_width == 0 { 80 } else { term_width };
    let (ascii_lines, image_printed, _width, _height) =
        if config.layout.as_deref() == Some("right") && logo::is_image_logo(config) {
            logo::get_logo_data_right(config, term_width)
        } else {
            logo::get_logo_data(config)
        };
    if !image_printed {
        for line in ascii_lines {
            println!("{line}");
        }
    }
    Ok(())
}
