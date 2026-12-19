//! Cursor handling and the text of the options menu.

use super::App;
use crate::cli::share;
use crate::cli::tui::fields::{
    self, AddonField, AdvancedField, Cursor, CustomXField, Field, LayerField, LogoField, Menu,
};
use crate::cli::tui::style::StyleField;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PaletteAction {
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

const PALETTE_ACTIONS: [(PaletteAction, &str, &str); 21] = [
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

impl App {
    pub(super) fn cursor(&mut self) -> &mut Cursor {
        match self.menu {
            Menu::Main => &mut self.main_cursor,
            Menu::Modules => &mut self.module_cursor,
            Menu::Share => &mut self.share_cursor,
            Menu::Plugins => &mut self.plugin_cursor,
            Menu::PluginDetail => &mut self.detail_cursor,
            Menu::Effects => &mut self.effect_cursor,
            Menu::EffectDetail => &mut self.detail_cursor,
            Menu::Extensions => &mut self.extension_cursor,
            Menu::ExtensionDetail => &mut self.detail_cursor,
            Menu::Commands => &mut self.command_cursor,
            Menu::Layers => &mut self.layer_cursor,
            Menu::LayerDetail => &mut self.detail_cursor,
            Menu::Resources => &mut self.resource_cursor,
            Menu::ModuleDetail => &mut self.detail_cursor,
            Menu::Logo => &mut self.logo_cursor,
            Menu::CustomX => &mut self.custom_cursor,
            Menu::Advanced => &mut self.advanced_cursor,
        }
    }

    fn cursor_selected(&self) -> usize {
        match self.menu {
            Menu::Main => self.main_cursor.selected,
            Menu::Modules => self.module_cursor.selected,
            Menu::Share => self.share_cursor.selected,
            Menu::Plugins => self.plugin_cursor.selected,
            Menu::PluginDetail => self.detail_cursor.selected,
            Menu::Effects => self.effect_cursor.selected,
            Menu::EffectDetail => self.detail_cursor.selected,
            Menu::Extensions => self.extension_cursor.selected,
            Menu::ExtensionDetail => self.detail_cursor.selected,
            Menu::Commands => self.command_cursor.selected,
            Menu::Layers => self.layer_cursor.selected,
            Menu::LayerDetail => self.detail_cursor.selected,
            Menu::Resources => self.resource_cursor.selected,
            Menu::ModuleDetail => self.detail_cursor.selected,
            Menu::Logo => self.logo_cursor.selected,
            Menu::CustomX => self.custom_cursor.selected,
            Menu::Advanced => self.advanced_cursor.selected,
        }
    }

    pub(super) fn menu_is_filterable(&self) -> bool {
        matches!(
            self.menu,
            Menu::Modules
                | Menu::Share
                | Menu::Plugins
                | Menu::Effects
                | Menu::Extensions
                | Menu::Commands
                | Menu::Layers
                | Menu::Resources
        )
    }

    fn matches_filter(&self, haystack: &str) -> bool {
        let query = self.filter.trim().to_ascii_lowercase();
        query.is_empty() || haystack.to_ascii_lowercase().contains(&query)
    }

    pub(super) fn filtered_indices(&self) -> Vec<usize> {
        if !self.menu_is_filterable() || self.filter.trim().is_empty() {
            return (0..self.menu_len()).collect();
        }
        match self.menu {
            Menu::Modules => self
                .modules
                .rows()
                .iter()
                .enumerate()
                .filter(|(_, row)| self.matches_filter(row.label()))
                .map(|(index, _)| index)
                .collect(),
            Menu::Share => self
                .module_keys
                .iter()
                .enumerate()
                .filter(|(_, key)| self.matches_filter(key))
                .map(|(index, _)| index)
                .collect(),
            Menu::Plugins => self
                .addons
                .plugins
                .iter()
                .enumerate()
                .filter(|(_, item)| {
                    self.matches_filter(&format!(
                        "{} {} {}",
                        item.name,
                        item.kind,
                        item.description.as_deref().unwrap_or("")
                    ))
                })
                .map(|(index, _)| index)
                .collect(),
            Menu::Effects => self
                .addons
                .effects
                .iter()
                .enumerate()
                .filter(|(_, item)| {
                    self.matches_filter(&format!(
                        "{} {}",
                        item.name,
                        item.description.as_deref().unwrap_or("")
                    ))
                })
                .map(|(index, _)| index)
                .collect(),
            Menu::Extensions => self
                .addons
                .extensions
                .iter()
                .enumerate()
                .filter(|(_, item)| {
                    self.matches_filter(&format!(
                        "{} {}",
                        item.name,
                        item.description.as_deref().unwrap_or("")
                    ))
                })
                .map(|(index, _)| index)
                .collect(),
            Menu::Commands => self
                .addons
                .commands
                .iter()
                .enumerate()
                .filter(|(_, item)| {
                    self.matches_filter(&format!(
                        "{} {}",
                        item.name,
                        item.description.as_deref().unwrap_or("")
                    ))
                })
                .map(|(index, _)| index)
                .collect(),
            Menu::Layers => self
                .addons
                .layers
                .iter()
                .enumerate()
                .filter(|(_, item)| {
                    self.matches_filter(&format!(
                        "{} {}",
                        item.name,
                        item.description.as_deref().unwrap_or("")
                    ))
                })
                .map(|(index, _)| index)
                .collect(),
            Menu::Resources => self
                .resources
                .iter()
                .enumerate()
                .filter(|(_, item)| {
                    self.matches_filter(&format!("{} {} {}", item.name, item.id, item.path))
                })
                .map(|(index, _)| index)
                .collect(),
            _ => (0..self.menu_len()).collect(),
        }
    }

    pub(super) fn selected_real_index(&self) -> usize {
        let indices = self.filtered_indices();
        indices
            .get(self.cursor_selected())
            .copied()
            .unwrap_or_else(|| {
                self.cursor_selected()
                    .min(self.menu_len().saturating_sub(1))
            })
    }

    fn menu_len(&self) -> usize {
        match self.menu {
            Menu::Main => fields::FIELDS.len(),
            Menu::Modules => self.modules.rows().len(),
            Menu::Share => self.module_keys.len(),
            Menu::Plugins => self.addons.plugins.len(),
            Menu::PluginDetail => self
                .detail_addon
                .map(|(_, index)| self.addons.plugin_fields(index).len())
                .unwrap_or(0),
            Menu::Effects => self.addons.effects.len(),
            Menu::EffectDetail => AddonField::EFFECT.len(),
            Menu::Extensions => self.addons.extensions.len(),
            Menu::ExtensionDetail => AddonField::EXTENSION.len(),
            Menu::Commands => self.addons.commands.len(),
            Menu::Layers => self.addons.layers.len(),
            Menu::LayerDetail => LayerField::ALL.len(),
            Menu::Resources => self.resources.len(),
            Menu::ModuleDetail => StyleField::ALL.len(),
            Menu::Logo => LogoField::ALL.len(),
            Menu::CustomX => CustomXField::ALL.len(),
            Menu::Advanced => AdvancedField::ALL.len(),
        }
    }

    pub(super) fn active_len(&self) -> usize {
        self.filtered_indices().len()
    }

    pub(super) fn visible_options(&mut self, rows: usize) -> Vec<(bool, String)> {
        let rows = rows.max(1);
        let indices = self.filtered_indices();
        let len = indices.len();
        let menu = self.menu;
        let (selected, scroll) = {
            let cursor = self.cursor();
            if len == 0 {
                cursor.selected = 0;
                cursor.scroll = 0;
                return Vec::new();
            }
            cursor.selected = cursor.selected.min(len - 1);
            if cursor.selected < cursor.scroll {
                cursor.scroll = cursor.selected;
            } else if cursor.selected >= cursor.scroll + rows {
                cursor.scroll = cursor.selected + 1 - rows;
            }
            cursor.scroll = cursor.scroll.min(len.saturating_sub(rows));
            (cursor.selected, cursor.scroll)
        };

        (scroll..len.min(scroll + rows))
            .map(|position| {
                let index = indices[position];
                let text = match menu {
                    Menu::Main => self.main_text(fields::FIELDS[index]),
                    Menu::Modules => self.module_row_text(index),
                    Menu::Share => self.share_text(&self.module_keys[index]),
                    Menu::Plugins => self.plugin_text(index),
                    Menu::PluginDetail => self.plugin_detail_text(position),
                    Menu::Effects => self.effect_text(index),
                    Menu::EffectDetail => self.effect_detail_text(position),
                    Menu::Extensions => self.extension_text(index),
                    Menu::ExtensionDetail => self.extension_detail_text(position),
                    Menu::Commands => self.command_text(index),
                    Menu::Layers => self.layer_text(index),
                    Menu::LayerDetail => self.layer_detail_text(position),
                    Menu::Resources => self.resource_text(index),
                    Menu::ModuleDetail => self.detail_text(StyleField::ALL[index]),
                    Menu::Logo => self.logo_text(LogoField::ALL[index]),
                    Menu::CustomX => self.custom_x_text(CustomXField::ALL[index]),
                    Menu::Advanced => self.advanced_text(AdvancedField::ALL[index]),
                };
                (position == selected, text)
            })
            .collect()
    }

    pub(super) fn palette_actions(&self) -> Vec<(PaletteAction, String)> {
        let query = self.palette_query.trim().to_ascii_lowercase();
        let mut matches: Vec<(&PaletteAction, &str, &str, u8)> = PALETTE_ACTIONS
            .iter()
            .filter_map(|(action, label, keywords)| {
                if query.is_empty() {
                    return Some((action, *label, *keywords, 0));
                }
                if label.to_ascii_lowercase().contains(&query) {
                    return Some((action, *label, *keywords, 0));
                }
                if keywords.contains(&query) {
                    return Some((action, *label, *keywords, 1));
                }
                None
            })
            .collect();
        matches.sort_by_key(|(_, _, _, rank)| *rank);
        matches
            .into_iter()
            .map(|(action, label, _, _)| (*action, label.to_string()))
            .collect()
    }

    pub(super) fn visible_palette_options(&mut self, rows: usize) -> Vec<(bool, String)> {
        let rows = rows.max(1);
        let actions = self.palette_actions();
        let len = actions.len();
        let (selected, scroll) = {
            let cursor = &mut self.palette_cursor;
            if len == 0 {
                cursor.selected = 0;
                cursor.scroll = 0;
                return Vec::new();
            }
            cursor.selected = cursor.selected.min(len - 1);
            if cursor.selected < cursor.scroll {
                cursor.scroll = cursor.selected;
            } else if cursor.selected >= cursor.scroll + rows {
                cursor.scroll = cursor.selected + 1 - rows;
            }
            cursor.scroll = cursor.scroll.min(len.saturating_sub(rows));
            (cursor.selected, cursor.scroll)
        };
        (scroll..len.min(scroll + rows))
            .map(|position| {
                let (_, label) = &actions[position];
                (position == selected, format!("  {label}"))
            })
            .collect()
    }

    fn main_text(&self, field: Field) -> String {
        let value = match field {
            Field::Layout => self.layout.clone(),
            Field::Theme => theme_label(&self.theme),
            Field::ShowKeys => on_off(self.show_keys).to_string(),
            Field::ShowColors => on_off(self.show_colors).to_string(),
            Field::PreviewAddons => {
                if self.preview_addons {
                    "on (info plugins; providers/effects/animations off)".to_string()
                } else {
                    "off (core-only preview)".to_string()
                }
            }
            Field::Modules => {
                let rows = self.modules.rows();
                let shown = rows
                    .iter()
                    .filter(|row| {
                        row.key
                            .as_deref()
                            .is_some_and(|key| self.modules.is_enabled(key))
                    })
                    .count();
                format!("{shown} shown  →")
            }
            Field::Share => format!("{} rule(s) excl. defaults  →", self.share_hide.len()),
            Field::Plugins => {
                let active = self
                    .addons
                    .plugins
                    .iter()
                    .filter(|item| self.plugin_is_active(&item.name))
                    .count();
                format!("{active}/{} active  →", self.addons.plugins.len())
            }
            Field::Effects => {
                let active = self
                    .addons
                    .effects
                    .iter()
                    .filter(|item| self.addons.effect_active(&item.name))
                    .count();
                format!("{active}/{} active  →", self.addons.effects.len())
            }
            Field::Extensions => {
                let active = self
                    .addons
                    .extensions
                    .iter()
                    .filter(|item| self.addons.extension_active(&item.name))
                    .count();
                format!("{active}/{} active  →", self.addons.extensions.len())
            }
            Field::Commands => format!("{} installed  →", self.addons.commands.len()),
            Field::Layers => format!(
                "{} installed, {} hooked  →",
                self.addons.layers.len(),
                self.layers_hooked()
            ),
            Field::Logo => {
                let path = self
                    .draft
                    .logo_text(LogoField::Path)
                    .or_else_nonempty(self.draft.logo_text(LogoField::Ascii));
                if path.is_empty() {
                    "→".to_string()
                } else {
                    format!("{path}  →")
                }
            }
            Field::CustomX => "→".to_string(),
            Field::Advanced => {
                let daemon = if self.draft.advanced_text(AdvancedField::Daemon) == "on" {
                    "daemon on"
                } else {
                    "daemon off"
                };
                format!("{daemon}  →")
            }
        };
        format!("{:<24} {value}", fields::label(field))
    }

    fn module_row_text(&self, index: usize) -> String {
        let rows = self.modules.rows();
        let Some(row) = rows.get(index) else {
            return String::new();
        };
        let indent = "  ".repeat(row.depth);
        if let Some(key) = &row.key {
            let shown = if self.modules.is_enabled(key) {
                "x"
            } else {
                " "
            };
            let badge = if key.starts_with("plugin:") {
                " [plugin]"
            } else {
                ""
            };
            format!(
                "{indent}{key:<24}{badge} [main:{shown}] [share:{}]",
                self.share_state(key)
            )
        } else {
            format!(
                "{indent}{:<24} [group]",
                row.title.as_deref().unwrap_or_default()
            )
        }
    }

    fn share_text(&self, key: &str) -> String {
        let shown = if self.modules.is_enabled(key) {
            "x"
        } else {
            " "
        };
        format!("{key:<24} [share:{}] [main:{shown}]", self.share_state(key))
    }

    fn resource_text(&self, index: usize) -> String {
        let Some(resource) = self.resources.get(index) else {
            return String::new();
        };
        let name = if resource.name.is_empty() {
            &resource.id
        } else {
            &resource.name
        };
        let lock = if resource.writable { "" } else { " [ro]" };
        format!("{name:<20} {}{lock}", resource.path)
    }

    fn plugin_text(&self, index: usize) -> String {
        let Some(item) = self.addons.plugins.get(index) else {
            return String::new();
        };
        let mark = if self.plugin_is_active(&item.name) {
            "x"
        } else {
            " "
        };
        format!(
            "[{mark}] {:<20} ({}) {}",
            item.name,
            item.kind,
            item.description.as_deref().unwrap_or("")
        )
    }

    fn plugin_detail_text(&self, index: usize) -> String {
        let Some((_, plugin_index)) = self.detail_addon else {
            return String::new();
        };
        let fields = self.addons.plugin_fields(plugin_index);
        let Some(field) = fields.get(index).copied() else {
            return String::new();
        };
        let value = self.addons.plugin_option(plugin_index, field);
        format!(
            "{:<14} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }

    fn effect_text(&self, index: usize) -> String {
        let Some(item) = self.addons.effects.get(index) else {
            return String::new();
        };
        let mark = if self.addons.effect_active(&item.name) {
            "x"
        } else {
            " "
        };
        format!(
            "[{mark}] {:<20} {}",
            item.name,
            item.description.as_deref().unwrap_or("")
        )
    }

    fn effect_detail_text(&self, index: usize) -> String {
        let Some((_, effect_index)) = self.detail_addon else {
            return String::new();
        };
        let Some(field) = AddonField::EFFECT.get(index).copied() else {
            return String::new();
        };
        let value = self.addons.effect_option(effect_index, field);
        format!(
            "{:<14} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }

    fn extension_text(&self, index: usize) -> String {
        let Some(item) = self.addons.extensions.get(index) else {
            return String::new();
        };
        let mark = if self.addons.extension_active(&item.name) {
            "x"
        } else {
            " "
        };
        format!(
            "[{mark}] {:<20} {}",
            item.name,
            item.description.as_deref().unwrap_or("")
        )
    }

    fn extension_detail_text(&self, index: usize) -> String {
        let Some((_, extension_index)) = self.detail_addon else {
            return String::new();
        };
        let Some(field) = AddonField::EXTENSION.get(index).copied() else {
            return String::new();
        };
        let value = self.addons.extension_option(extension_index, field);
        format!(
            "{:<14} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }

    fn layer_text(&self, index: usize) -> String {
        let Some(item) = self.addons.layers.get(index) else {
            return String::new();
        };
        let hooks = self.layer_hooks(&item.name);
        if hooks.is_empty() {
            format!(
                "{:<20} {}",
                item.name,
                item.description.as_deref().unwrap_or("")
            )
        } else {
            format!(
                "{:<20} {}  [{}]",
                item.name,
                item.description.as_deref().unwrap_or(""),
                hooks.join(", ")
            )
        }
    }

    fn layer_detail_text(&self, field_index: usize) -> String {
        let Some((_, layer_index)) = self.detail_addon else {
            return String::new();
        };
        let Some(field) = LayerField::ALL.get(field_index).copied() else {
            return String::new();
        };
        let value = self.addons.layer_option(layer_index, field);
        let mark = if matches!(field, LayerField::PreFetch | LayerField::PostRender) {
            if value == "on" { "[x]" } else { "[ ]" }
        } else {
            "   "
        };
        format!(
            "{mark} {:<20} {}  (preview disabled)",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }

    fn layer_hooks(&self, name: &str) -> Vec<String> {
        self.addons
            .layer_hooks(name)
            .into_iter()
            .map(|hook| {
                match hook {
                    crate::config::LayerHook::PreFetch => "pre_fetch",
                    crate::config::LayerHook::PostRender => "post_render",
                }
                .to_string()
            })
            .collect()
    }

    fn layers_hooked(&self) -> usize {
        self.addons
            .layer_configs
            .iter()
            .filter(|layer| !layer.hooks.is_empty())
            .count()
    }

    fn command_text(&self, index: usize) -> String {
        let Some(item) = self.addons.commands.get(index) else {
            return String::new();
        };
        format!(
            "{:<20} {}",
            item.name,
            item.description.as_deref().unwrap_or("")
        )
    }

    fn detail_text(&self, field: StyleField) -> String {
        let Some(module) = &self.detail_module else {
            return String::new();
        };
        let value = self.style.get(module, field);
        format!(
            "{:<10} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }

    fn logo_text(&self, field: LogoField) -> String {
        let value = self.draft.logo_text(field);
        format!(
            "{:<20} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }

    fn custom_x_text(&self, field: CustomXField) -> String {
        let value = self.draft.custom_x_text(field);
        format!(
            "{:<16} {}",
            field.label(),
            if value.is_empty() { "(empty)" } else { &value }
        )
    }

    fn advanced_text(&self, field: AdvancedField) -> String {
        let value = self.draft.advanced_text(field);
        format!("{:<20} {value}", field.label())
    }

    pub(super) fn plugin_is_active(&self, name: &str) -> bool {
        self.addons.plugin_active(name) || self.modules.is_plugin_enabled(&format!("plugin:{name}"))
    }

    fn share_state(&self, key: &str) -> &'static str {
        if share::is_hidden(key, &[]) {
            "default"
        } else if self
            .share_hide
            .iter()
            .any(|pattern| share::matches_hidden(key, pattern))
        {
            "hidden"
        } else {
            "show"
        }
    }
}

trait NonEmptyOption {
    fn or_else_nonempty(self, fallback: String) -> String;
}

impl NonEmptyOption for String {
    fn or_else_nonempty(self, fallback: String) -> String {
        if self.is_empty() { fallback } else { self }
    }
}

pub(super) fn theme_label(theme: &Option<String>) -> String {
    theme.clone().unwrap_or_else(|| "(none)".to_string())
}

pub(super) fn on_off(value: bool) -> &'static str {
    if value { "on" } else { "off" }
}
