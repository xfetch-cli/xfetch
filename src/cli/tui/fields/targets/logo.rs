#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum LogoField {
    Path,
    Ascii,
    Width,
    Height,
    Gap,
    Padding,
    Type,
    KittyTransfer,
    Kitty,
    Color,
    Colors,
}

impl LogoField {
    pub(crate) const ALL: [Self; 11] = [
        Self::Path,
        Self::Ascii,
        Self::Width,
        Self::Height,
        Self::Gap,
        Self::Padding,
        Self::Type,
        Self::KittyTransfer,
        Self::Kitty,
        Self::Color,
        Self::Colors,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Path => "logo_path",
            Self::Ascii => "ascii",
            Self::Width => "logo_width",
            Self::Height => "logo_height",
            Self::Gap => "logo_gap",
            Self::Padding => "logo_padding",
            Self::Type => "logo_type",
            Self::KittyTransfer => "logo_kitty_transfer",
            Self::Kitty => "logo_kitty",
            Self::Color => "logo_color",
            Self::Colors => "logo_colors",
        }
    }

    pub(in crate::cli::tui::fields) fn key(self) -> &'static str {
        self.label()
    }
}
