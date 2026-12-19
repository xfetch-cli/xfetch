//! Editable option rows and submenu selection.

mod draft;
mod editor;
mod enums;
mod targets;

#[cfg(test)]
mod tests;

pub(crate) use draft::ConfigDraft;
pub(crate) use editor::Editor;
pub(crate) use enums::{Cursor, Field, Menu};
pub(crate) use targets::{
    AddonField, AddonTarget, AdvancedField, CustomXField, EditorTarget, LayerField, LogoField,
};

pub(crate) const FIELDS: &[Field] = &[
    Field::Layout,
    Field::Theme,
    Field::ShowKeys,
    Field::ShowColors,
    Field::PreviewAddons,
    Field::Modules,
    Field::Share,
    Field::Plugins,
    Field::Effects,
    Field::Extensions,
    Field::Commands,
    Field::Layers,
    Field::Logo,
    Field::CustomX,
    Field::Advanced,
];

pub(crate) fn label(field: Field) -> &'static str {
    match field {
        Field::Layout => "layout",
        Field::Theme => "theme",
        Field::ShowKeys => "show_keys",
        Field::ShowColors => "show_colors",
        Field::PreviewAddons => "preview_addons",
        Field::Modules => "modules",
        Field::Share => "share",
        Field::Plugins => "plugins",
        Field::Effects => "effects",
        Field::Extensions => "extensions",
        Field::Commands => "commands",
        Field::Layers => "layers",
        Field::Logo => "logo",
        Field::CustomX => "custom_x",
        Field::Advanced => "advanced",
    }
}
