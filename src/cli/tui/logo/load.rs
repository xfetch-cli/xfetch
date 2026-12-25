//! Configured logo resolution and fallback selection.

use crate::config::{Config, FramePaths};
use crate::ui::expand_path;
use std::path::PathBuf;

use super::style::{ascii_logo, is_image, read_ascii, style_lines};

#[derive(Clone)]
pub(crate) enum ConfiguredLogo {
    Ascii { lines: Vec<String>, width: usize },
    Image(PathBuf),
    UnsupportedSvg(PathBuf),
    Missing(String),
}

pub(crate) fn load(config: &Config) -> Option<ConfiguredLogo> {
    if let Some(path) = &config.logo_path {
        let path_buf = expand_path(path);
        if is_image(config, path) {
            if !path_buf.exists() {
                return Some(ConfiguredLogo::Missing(path.clone()));
            }
            if path.to_ascii_lowercase().ends_with(".svg") {
                return Some(ConfiguredLogo::UnsupportedSvg(path_buf));
            }
            return Some(ConfiguredLogo::Image(path_buf));
        }
        return Some(match read_ascii(&path_buf, config) {
            Some(lines) => ascii_logo(lines),
            None => ConfiguredLogo::Missing(path.clone()),
        });
    }
    if let Some(path) = &config.ascii {
        let path_buf = expand_path(path);
        return Some(match read_ascii(&path_buf, config) {
            Some(lines) => ascii_logo(lines),
            None => ConfiguredLogo::Missing(path.clone()),
        });
    }
    if let Some(animation) = &config.logo_animation
        && let Some(frames_path) = &animation.frames_path
    {
        if let Some(mut frames) = crate::ui::load_animation_frames(animation)
            && !frames.is_empty()
        {
            return Some(ascii_logo(frames.remove(0)));
        }
        let detail = match frames_path {
            FramePaths::Single(path) => path.clone(),
            FramePaths::Multiple(paths) => paths.join(", "),
        };
        return Some(ConfiguredLogo::Missing(format!(
            "animation frames: {detail}"
        )));
    }
    let mut lines: Vec<String> = crate::ui::get_default_ascii()
        .lines()
        .map(str::to_string)
        .collect();
    style_lines(&mut lines, config);
    Some(ascii_logo(lines))
}
