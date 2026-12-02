//! Editable option rows and submenu selection.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    Layout,
    Theme,
    ShowKeys,
    ShowColors,
    Modules,
    Share,
}

#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Cursor {
    pub selected: usize,
    pub scroll: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Menu {
    Main,
    Modules,
    Share,
}

impl Menu {
    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Main => "options",
            Self::Modules => "modules (space toggle, h share, esc back)",
            Self::Share => "share mode (space toggle, esc back)",
        }
    }
}

pub(crate) const FIELDS: &[Field] = &[
    Field::Layout,
    Field::Theme,
    Field::ShowKeys,
    Field::ShowColors,
    Field::Modules,
    Field::Share,
];

pub(crate) fn label(field: Field) -> &'static str {
    match field {
        Field::Layout => "layout",
        Field::Theme => "theme",
        Field::ShowKeys => "show_keys",
        Field::ShowColors => "show_colors",
        Field::Modules => "modules",
        Field::Share => "share",
    }
}

#[cfg(test)]
mod tests;
