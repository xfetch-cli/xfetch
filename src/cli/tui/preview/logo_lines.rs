use super::super::logo::{self, ConfiguredLogo};
use super::super::platform;
use super::cache::PreviewCache;
use crate::config::Config;
use console::strip_ansi_codes;

pub(super) fn logo_lines(
    cache: &mut PreviewCache,
    config: &Config,
    width: usize,
    height: usize,
) -> (usize, Vec<String>) {
    let mut logo_lines = Vec::new();
    let mut logo_width = 0;
    if let Some(configured) = cache.logo(config).cloned() {
        match configured {
            ConfiguredLogo::Ascii { lines, width } => {
                logo_width = width;
                logo_lines = lines;
            }
            ConfiguredLogo::Image(path) => {
                let max_cols = config
                    .logo_width
                    .map(|value| value as usize)
                    .unwrap_or_else(|| platform::logo_width_cells(width, width.saturating_sub(20)))
                    .min(width.saturating_sub(2))
                    .max(1);
                let max_rows = config
                    .logo_height
                    .map(|value| value as usize)
                    .unwrap_or(height)
                    .min(height)
                    .max(1);
                let key = format!(
                    "{:?}|{:?}|{max_cols}|{max_rows}",
                    path,
                    std::fs::metadata(&path)
                        .and_then(|meta| meta.modified())
                        .ok()
                );
                let lines = match &cache.image_cache {
                    Some((cached_key, lines)) if *cached_key == key => lines.clone(),
                    _ => {
                        let lines =
                            logo::image_lines(&path, max_cols, max_rows).unwrap_or_default();
                        cache.image_cache = Some((key, lines.clone()));
                        lines
                    }
                };
                if lines.is_empty() {
                    logo_lines = vec![format!("[image logo: {}]", path.display())];
                } else {
                    logo_width = lines
                        .iter()
                        .map(|line| console::measure_text_width(&strip_ansi_codes(line)))
                        .max()
                        .unwrap_or(0);
                    logo_lines = lines;
                }
            }
            ConfiguredLogo::UnsupportedSvg(path) => {
                logo_lines = vec![format!("[SVG logo: {}]", path.display())];
            }
            ConfiguredLogo::Missing(path) => {
                logo_lines = vec![format!("[logo not found: {path}]")];
            }
        }
    }
    (logo_width, logo_lines)
}
