#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StyleField {
    Label,
    Icon,
    Color,
    Format,
}

impl StyleField {
    pub(crate) const ALL: [Self; 4] = [Self::Label, Self::Icon, Self::Color, Self::Format];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Label => "label",
            Self::Icon => "icon",
            Self::Color => "color",
            Self::Format => "format",
        }
    }

    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Label => "labels",
            Self::Icon => "icons",
            Self::Color => "colors",
            Self::Format => "formats",
        }
    }
}
