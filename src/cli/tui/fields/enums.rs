#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Field {
    Layout,
    Theme,
    ShowKeys,
    ShowColors,
    PreviewAddons,
    Modules,
    Share,
    Plugins,
    Effects,
    Extensions,
    Commands,
    Layers,
    Logo,
    CustomX,
    Advanced,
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
    PluginDetail,
    Effects,
    EffectDetail,
    Extensions,
    ExtensionDetail,
    Commands,
    Layers,
    LayerDetail,
    Resources,
    ModuleDetail,
    Logo,
    CustomX,
    Advanced,
}

impl Menu {
    pub(crate) fn title(self) -> &'static str {
        match self {
            Self::Main => "options",
            Self::Modules => {
                "modules (space toggle, enter style, J/K reorder, g group, i in, o out, h share)"
            }
            Self::Share => "share mode (space toggle, esc back)",
            Self::Plugins => "plugins (space toggle, enter options, esc back)",
            Self::PluginDetail => "plugin options (enter edit, space toggle, esc back)",
            Self::Effects => "effects (space toggle, enter options, esc back)",
            Self::EffectDetail => "effect options (enter edit, esc back)",
            Self::Extensions => "extensions (space toggle, enter resources, e options, esc back)",
            Self::ExtensionDetail => "extension options (enter edit, esc back)",
            Self::Commands => "commands (listing; enter/d runs describe, esc back)",
            Self::Layers => "layers (space/enter hooks and options; d describe; esc back)",
            Self::LayerDetail => "layer hooks and options (enter edit or toggle, esc back)",
            Self::Resources => "resources (enter edit, esc back)",
            Self::ModuleDetail => "module style",
            Self::Logo => "logo (enter edit, ←/→ cycle, esc back)",
            Self::CustomX => "custom_x (enter edit, esc back)",
            Self::Advanced => "advanced (enter edit/toggle, esc back)",
        }
    }
}
