//! Editable option rows and submenu selection.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    Layout,
    Theme,
    ShowKeys,
    ShowColors,
    Modules,
    Share,
    Plugins,
    Effects,
    Extensions,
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
    Plugins,
    Effects,
    Extensions,
    Resources,
    ModuleDetail,
}

impl Menu {
    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Main => "options",
            Self::Modules => "modules (space toggle, enter style, h share, esc back)",
            Self::Share => "share mode (space toggle, esc back)",
            Self::Plugins => "plugins (space toggle, esc back)",
            Self::Effects => "effects (space toggle, esc back)",
            Self::Extensions => "extensions (space toggle, enter resources, esc back)",
            Self::Resources => "resources (enter edit, esc back)",
            Self::ModuleDetail => "module style",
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
    Field::Plugins,
    Field::Effects,
    Field::Extensions,
];

pub(crate) fn label(field: Field) -> &'static str {
    match field {
        Field::Layout => "layout",
        Field::Theme => "theme",
        Field::ShowKeys => "show_keys",
        Field::ShowColors => "show_colors",
        Field::Modules => "modules",
        Field::Share => "share",
        Field::Plugins => "plugins",
        Field::Effects => "effects",
        Field::Extensions => "extensions",
    }
}

#[cfg(test)]
mod tests;
