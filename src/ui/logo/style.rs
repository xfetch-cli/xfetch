use crate::config::Config;
use crate::ui::renders::color_sgr;

/// Applies trailing-space trimming, `logo_padding` and
/// `logo_color`/`logo_colors` to the loaded ASCII logo.
pub(super) fn style_ascii_lines(lines: &mut [String], config: &Config) {
    for line in lines.iter_mut() {
        *line = line.trim_end().to_string();
    }
    if let Some(pad) = config.logo_padding {
        let pad_str = " ".repeat(pad);
        for line in lines.iter_mut() {
            *line = format!("{}{}", pad_str, line);
        }
    }
    if let Some(colors) = &config.logo_colors
        && !colors.is_empty()
    {
        for (row, line) in lines.iter_mut().enumerate() {
            let code = color_sgr(&colors[row % colors.len()]);
            *line = format!("\x1b[{}m{}\x1b[0m", code, line);
        }
    } else if let Some(color) = &config.logo_color {
        let code = color_sgr(color);
        for line in lines.iter_mut() {
            *line = format!("\x1b[{}m{}\x1b[0m", code, line);
        }
    }
}

/// Applies `logo_padding` and `logo_color`/`logo_colors` to animation frames
/// produced by a plugin. Lines that already contain ANSI styling are left
/// untouched.
pub fn apply_logo_style(frames: &mut [xfetch_plugin_api::AnimationFrame], config: &Config) {
    let pad = config.logo_padding.unwrap_or(0);
    let row_colors: Option<Vec<String>> = config
        .logo_colors
        .as_ref()
        .filter(|c| !c.is_empty())
        .map(|cs| cs.iter().map(|c| color_sgr(c)).collect());
    let single_color = config.logo_color.as_ref().map(|c| color_sgr(c));
    for frame in frames {
        for (row, line) in frame.lines.iter_mut().enumerate() {
            if pad > 0 {
                *line = format!("{}{}", " ".repeat(pad), line);
            }
            let code = row_colors
                .as_ref()
                .map(|cs| cs[row % cs.len()].clone())
                .or_else(|| single_color.clone());
            if let Some(code) = code
                && !line.contains('\u{1b}')
            {
                *line = format!("\x1b[{}m{}\x1b[0m", code, line);
            }
        }
    }
}
