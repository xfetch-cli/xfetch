use crate::config::Config;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in super::super) enum Arrangement {
    ContentOnly,
    LogoLeft,
    LogoRight,
    StackedFirst,
    StackedLast,
}

pub(in super::super) struct PreviewStyle {
    layout: String,
    pub(in super::super) hide_logo: bool,
}

impl PreviewStyle {
    pub(in super::super) fn from_config(config: &Config) -> Self {
        let layout = config
            .layout
            .clone()
            .unwrap_or_else(|| "default".to_string());
        Self {
            hide_logo: layout == "minimal",
            layout,
        }
    }

    pub(in super::super) fn arrangement(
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
