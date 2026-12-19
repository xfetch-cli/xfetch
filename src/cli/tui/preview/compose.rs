use super::*;
use crate::cli::tui::draw::fit_ansi;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Arrangement {
    ContentOnly,
    LogoLeft,
    LogoRight,
    StackedFirst,
    StackedLast,
}

pub(super) struct PreviewStyle {
    layout: String,
    pub(super) hide_logo: bool,
}

impl PreviewStyle {
    pub(super) fn from_config(config: &Config) -> Self {
        let layout = config
            .layout
            .clone()
            .unwrap_or_else(|| "default".to_string());
        Self {
            hide_logo: layout == "minimal",
            layout,
        }
    }

    pub(super) fn arrangement(
        &self,
        logo_width: usize,
        gap: usize,
        width: usize,
        has_logo: bool,
    ) -> Arrangement {
        if !has_logo {
            return Arrangement::ContentOnly;
        }
        if self.hide_logo {
            return Arrangement::ContentOnly;
        }
        if self.layout == "horizontal" {
            return Arrangement::StackedFirst;
        }
        if self.layout == "bottom" {
            return Arrangement::StackedLast;
        }
        let fits = logo_width + gap + 10 <= width;
        if self.layout == "right" {
            return if fits {
                Arrangement::LogoRight
            } else {
                Arrangement::StackedFirst
            };
        }
        if fits {
            Arrangement::LogoLeft
        } else {
            Arrangement::StackedFirst
        }
    }
}

pub(super) fn compose(
    content: &[String],
    logo_width: usize,
    logo_lines: &[String],
    gap: usize,
    arrangement: Arrangement,
    width: usize,
    height: usize,
) -> Vec<String> {
    if logo_lines.is_empty() || arrangement == Arrangement::ContentOnly {
        return content
            .iter()
            .take(height)
            .map(|line| fit_ansi(line, width))
            .collect();
    }

    let mut lines = Vec::new();
    match arrangement {
        Arrangement::LogoLeft | Arrangement::LogoRight => {
            let content_width = width.saturating_sub(logo_width + gap);
            let rows = logo_lines.len().max(content.len());
            for row in 0..rows {
                let logo = logo_lines
                    .get(row)
                    .map(|line| fit_ansi(line, logo_width))
                    .unwrap_or_else(|| " ".repeat(logo_width));
                let content = content
                    .get(row)
                    .map(|line| fit_ansi(line, content_width))
                    .unwrap_or_else(|| " ".repeat(content_width));
                let gap = " ".repeat(gap);
                if arrangement == Arrangement::LogoLeft {
                    lines.push(format!("{logo}{gap}{content}"));
                } else {
                    lines.push(format!("{content}{gap}{logo}"));
                }
            }
        }
        Arrangement::StackedFirst | Arrangement::StackedLast => {
            let (first, second) = if arrangement == Arrangement::StackedFirst {
                (logo_lines, content)
            } else {
                (content, logo_lines)
            };
            for line in first {
                lines.push(fit_ansi(line, width));
            }
            if !second.is_empty() {
                lines.push(String::new());
                for line in second {
                    lines.push(fit_ansi(line, width));
                }
            }
        }
        Arrangement::ContentOnly => unreachable!(),
    }
    lines.truncate(height);
    lines
}
