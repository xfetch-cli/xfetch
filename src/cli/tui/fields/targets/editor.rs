use super::addon::{AddonField, AddonTarget};
use super::advanced::AdvancedField;
use super::custom_x::CustomXField;
use super::layer::LayerField;
use super::logo::LogoField;
use crate::cli::tui::style::StyleField;

#[derive(Debug, Clone)]
pub(crate) enum EditorTarget {
    Style {
        module: String,
        field: StyleField,
    },
    Advanced(AdvancedField),
    Logo(LogoField),
    CustomX(CustomXField),
    Addon {
        target: AddonTarget,
        index: usize,
        field: AddonField,
    },
    Layer {
        index: usize,
        field: LayerField,
    },
    GroupTitle {
        path: Vec<usize>,
        create: bool,
    },
}

impl EditorTarget {
    pub(crate) fn label(&self) -> &'static str {
        match self {
            Self::Style { field, .. } => field.label(),
            Self::Advanced(field) => field.label(),
            Self::Logo(field) => field.label(),
            Self::CustomX(field) => field.label(),
            Self::Addon { field, .. } => field.label(),
            Self::Layer { field, .. } => field.label(),
            Self::GroupTitle { .. } => "group title",
        }
    }
}
