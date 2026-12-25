#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum CustomXField {
    Top,
    Bottom,
    Left,
    Right,
    Fill,
    Padding,
    Width,
    FullMargin,
    GroupTitle,
    Divider,
    DividerBetween,
    ModuleTop,
    ModuleBottom,
    HeaderLines,
    FooterLines,
}

impl CustomXField {
    pub(crate) const ALL: [Self; 15] = [
        Self::Top,
        Self::Bottom,
        Self::Left,
        Self::Right,
        Self::Fill,
        Self::Padding,
        Self::Width,
        Self::FullMargin,
        Self::GroupTitle,
        Self::Divider,
        Self::DividerBetween,
        Self::ModuleTop,
        Self::ModuleBottom,
        Self::HeaderLines,
        Self::FooterLines,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Left => "left",
            Self::Right => "right",
            Self::Fill => "fill",
            Self::Padding => "padding",
            Self::Width => "width",
            Self::FullMargin => "full_margin",
            Self::GroupTitle => "group_title",
            Self::Divider => "divider",
            Self::DividerBetween => "divider_between",
            Self::ModuleTop => "module_top",
            Self::ModuleBottom => "module_bottom",
            Self::HeaderLines => "header_lines",
            Self::FooterLines => "footer_lines",
        }
    }
}
