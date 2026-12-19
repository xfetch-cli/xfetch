//! Command palette actions and their search metadata.

use crate::cli::tui::fields::Menu;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::cli::tui::app) enum PaletteAction {
    Save,
    Refresh,
    TogglePreviewAddons,
    Open(Menu),
    Logo,
    CustomX,
    Advanced,
    Help,
    Quit,
}

pub(super) const PALETTE_ACTIONS: [(PaletteAction, &str, &str); 21] = [
    (PaletteAction::Save, "save config", "save write persist"),
    (
        PaletteAction::Refresh,
        "refresh probes",
        "refresh reload cache",
    ),
    (
        PaletteAction::TogglePreviewAddons,
        "toggle preview_addons",
        "plugins preview addons",
    ),
    (
        PaletteAction::Open(Menu::Main),
        "layout and theme",
        "layout theme show_keys show_colors",
    ),
    (
        PaletteAction::Open(Menu::Modules),
        "edit modules",
        "modules groups reorder",
    ),
    (
        PaletteAction::Open(Menu::Share),
        "edit share_hide",
        "share hide",
    ),
    (
        PaletteAction::Open(Menu::Plugins),
        "edit plugins",
        "plugins info logo animation",
    ),
    (
        PaletteAction::Open(Menu::Effects),
        "edit effects",
        "effects",
    ),
    (
        PaletteAction::Open(Menu::Extensions),
        "edit extensions",
        "extensions providers resources",
    ),
    (
        PaletteAction::Open(Menu::Commands),
        "list commands",
        "commands describe",
    ),
    (
        PaletteAction::Open(Menu::Layers),
        "edit layers",
        "layers hooks args timeout describe",
    ),
    (
        PaletteAction::Logo,
        "edit logo",
        "logo image ascii colors kitty",
    ),
    (
        PaletteAction::CustomX,
        "edit custom_x",
        "custom_x frame border",
    ),
    (
        PaletteAction::Advanced,
        "edit advanced",
        "advanced daemon cache ip header icons wsl",
    ),
    (PaletteAction::Help, "show help", "help keys"),
    (PaletteAction::Quit, "quit", "quit exit"),
    (PaletteAction::Open(Menu::Main), "layout", "layout"),
    (PaletteAction::Open(Menu::Main), "theme", "theme colors"),
    (PaletteAction::Open(Menu::Modules), "modules", "modules"),
    (PaletteAction::Open(Menu::Plugins), "plugins", "plugins"),
    (PaletteAction::Open(Menu::Layers), "layers", "layers"),
];
