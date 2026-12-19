//! Keyboard handling and option activation.

use super::menu::PaletteAction;
use super::menu::on_off;
use super::{App, ConfirmAction};
use crate::cli::share;
use crate::cli::tui::addons::AddonItem;
use crate::cli::tui::fields::{
    self, AddonField, AddonTarget, AdvancedField, CustomXField, Editor, EditorTarget, Field,
    LayerField, LogoField, Menu,
};
use crate::cli::tui::modules::ModuleRow;
use crate::cli::tui::style::StyleField;
use crate::config::apply_theme_to_config;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::io;

impl App {
    pub(super) fn handle_key(&mut self, key: KeyEvent) -> io::Result<bool> {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        if let Some(action) = self.pending_confirm {
            return Ok(self.handle_confirm(action, key));
        }
        if self.editor.is_some() {
            if ctrl && key.code == KeyCode::Char('c') {
                self.status = "finish or cancel the current edit first (enter/esc)".to_string();
                return Ok(false);
            }
            self.handle_editor(key);
            return Ok(false);
        }
        if ctrl && key.code == KeyCode::Char('c') {
            return self.request_quit();
        }
        if self.show_help {
            if matches!(
                key.code,
                KeyCode::Char('?') | KeyCode::Esc | KeyCode::Char('q') | KeyCode::Enter
            ) {
                self.show_help = false;
                self.status = "help closed".to_string();
            }
            return Ok(false);
        }
        if self.palette {
            return self.handle_palette_key(key);
        }
        if self.filter_edit {
            self.handle_filter_key(key);
            return Ok(false);
        }
        if ctrl {
            match key.code {
                KeyCode::Char('p') => self.open_palette(),
                KeyCode::Char('s') => self.save(),
                KeyCode::Char('r') => self.refresh(),
                _ => {}
            }
            return Ok(false);
        }
        if alt {
            return Ok(false);
        }
        match key.code {
            KeyCode::Char('q') => return self.request_quit(),
            KeyCode::Esc => {
                if !self.filter.is_empty() {
                    self.filter.clear();
                    self.cursor().selected = 0;
                    self.cursor().scroll = 0;
                    self.status = "filter cleared".to_string();
                } else if self.menu == Menu::Main {
                    if let Some(snapshot) = self.route_stack.pop() {
                        if self.is_dirty() {
                            self.route_stack.push(snapshot);
                            self.pending_confirm = Some(ConfirmAction::DiscardRoute);
                            self.status =
                                "unsaved changes in this config: y discard, esc cancel".to_string();
                        } else {
                            self.restore(snapshot);
                        }
                    } else if self.is_dirty() {
                        self.pending_confirm = Some(ConfirmAction::Quit);
                        self.status = "unsaved changes: q/y discard, esc cancel".to_string();
                    } else {
                        return Ok(true);
                    }
                } else {
                    self.go_back();
                }
            }
            KeyCode::Char('?') => {
                self.show_help = true;
                self.status = "help".to_string();
            }
            KeyCode::Char(':') => self.open_palette(),
            KeyCode::Char('/') => {
                if self.menu_is_filterable() {
                    self.filter_edit = true;
                    self.status = "type to filter; enter applies, esc clears".to_string();
                } else {
                    self.status = "current menu is not filterable".to_string();
                }
            }
            KeyCode::Home => {
                let cursor = self.cursor();
                cursor.selected = 0;
                cursor.scroll = 0;
            }
            KeyCode::End => {
                let len = self.active_len();
                let cursor = self.cursor();
                cursor.selected = len.saturating_sub(1);
            }
            KeyCode::PageUp => self.move_selection(-10),
            KeyCode::PageDown => self.move_selection(10),
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            KeyCode::Left => {
                if self.menu == Menu::Main {
                    self.adjust_main(-1);
                } else if matches!(
                    self.menu,
                    Menu::PluginDetail
                        | Menu::EffectDetail
                        | Menu::ExtensionDetail
                        | Menu::LayerDetail
                        | Menu::Logo
                        | Menu::Advanced
                ) {
                    self.adjust_detail(-1);
                } else {
                    self.go_back();
                }
            }
            KeyCode::Right => {
                if self.menu == Menu::Main {
                    self.adjust_main(1);
                } else if matches!(
                    self.menu,
                    Menu::PluginDetail
                        | Menu::EffectDetail
                        | Menu::ExtensionDetail
                        | Menu::LayerDetail
                        | Menu::Logo
                        | Menu::Advanced
                ) {
                    self.adjust_detail(1);
                } else if self.menu == Menu::ModuleDetail {
                    self.start_editor();
                } else {
                    self.toggle_active();
                }
            }
            KeyCode::Char(' ') => match self.menu {
                Menu::Main => self.activate_main(),
                Menu::ModuleDetail => self.start_editor(),
                Menu::Extensions => self.open_resources(),
                Menu::Resources => self.open_resource(),
                Menu::PluginDetail
                | Menu::EffectDetail
                | Menu::ExtensionDetail
                | Menu::LayerDetail
                | Menu::Logo
                | Menu::CustomX
                | Menu::Advanced => self.activate_detail(),
                Menu::Commands => self.describe_command(),
                Menu::Layers => self.open_addon_detail(AddonTarget::Layer),
                _ => self.toggle_active(),
            },
            KeyCode::Enter => match self.menu {
                Menu::Main => self.activate_main(),
                Menu::Modules => self.open_module(),
                Menu::ModuleDetail => self.start_editor(),
                Menu::Plugins => self.open_addon_detail(AddonTarget::Plugin),
                Menu::Effects => self.open_addon_detail(AddonTarget::Effect),
                Menu::Extensions => self.open_resources(),
                Menu::Commands => self.describe_command(),
                Menu::Layers => self.open_addon_detail(AddonTarget::Layer),
                Menu::Resources => self.open_resource(),
                Menu::PluginDetail
                | Menu::EffectDetail
                | Menu::ExtensionDetail
                | Menu::LayerDetail
                | Menu::Logo
                | Menu::CustomX
                | Menu::Advanced => self.activate_detail(),
                Menu::Share => self.toggle_active(),
            },
            KeyCode::Char('h') => {
                if matches!(self.menu, Menu::Modules | Menu::Share) {
                    self.toggle_share_selected();
                } else {
                    self.status = "open modules or share to edit visibility".to_string();
                }
            }
            KeyCode::Char('J') => {
                if self.menu == Menu::Modules {
                    self.move_module(1);
                }
            }
            KeyCode::Char('K') => {
                if self.menu == Menu::Modules {
                    self.move_module(-1);
                }
            }
            KeyCode::Char('g') => {
                if self.menu == Menu::Modules {
                    self.create_group_from_selected();
                }
            }
            KeyCode::Char('e') => match self.menu {
                Menu::Modules => self.rename_selected_group(),
                Menu::Extensions => self.open_addon_detail(AddonTarget::Extension),
                _ => {}
            },
            KeyCode::Char('i') => {
                if self.menu == Menu::Modules {
                    self.indent_selected();
                }
            }
            KeyCode::Char('o') => {
                if self.menu == Menu::Modules {
                    self.outdent_or_dissolve_selected();
                }
            }
            KeyCode::Char('d') => {
                if self.menu == Menu::Commands {
                    self.describe_command();
                } else if self.menu == Menu::Layers {
                    self.describe_layer();
                }
            }
            KeyCode::Char('s') => self.save(),
            KeyCode::Char('r') => self.refresh(),
            _ => {}
        }
        Ok(false)
    }

    pub(super) fn handle_paste(&mut self, text: &str) {
        if let Some(editor) = &mut self.editor {
            editor.insert_str(text);
        } else if self.filter_edit {
            let cleaned: String = text.chars().filter(|ch| !ch.is_control()).collect();
            self.filter.push_str(&cleaned);
            let cursor = self.cursor();
            cursor.selected = 0;
            cursor.scroll = 0;
        } else if self.palette {
            let cleaned: String = text.chars().filter(|ch| !ch.is_control()).collect();
            self.palette_query.push_str(&cleaned);
            self.palette_cursor.selected = 0;
            self.palette_cursor.scroll = 0;
        }
    }

    fn handle_filter_key(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Enter => {
                self.filter_edit = false;
                self.status = if self.filter.is_empty() {
                    "filter cleared".to_string()
                } else {
                    format!("filter: {}", self.filter)
                };
            }
            KeyCode::Esc => {
                self.filter.clear();
                self.filter_edit = false;
                self.cursor().selected = 0;
                self.cursor().scroll = 0;
                self.status = "filter cleared".to_string();
            }
            KeyCode::Backspace => {
                self.filter.pop();
                self.cursor().selected = 0;
                self.cursor().scroll = 0;
            }
            KeyCode::Up => {
                self.filter_edit = false;
                self.move_selection(-1);
            }
            KeyCode::Down => {
                self.filter_edit = false;
                self.move_selection(1);
            }
            KeyCode::Char(ch)
                if !key.modifiers.contains(KeyModifiers::CONTROL)
                    && !key.modifiers.contains(KeyModifiers::ALT)
                    && !ch.is_control() =>
            {
                self.filter.push(ch);
                self.cursor().selected = 0;
                self.cursor().scroll = 0;
            }
            _ => {}
        }
    }

    fn open_palette(&mut self) {
        self.palette = true;
        self.palette_query.clear();
        self.palette_cursor = Default::default();
        self.status = "command palette: type to filter, enter runs, esc cancels".to_string();
    }

    fn handle_palette_key(&mut self, key: KeyEvent) -> io::Result<bool> {
        match key.code {
            KeyCode::Esc => {
                self.palette = false;
                self.palette_query.clear();
                self.status = "palette closed".to_string();
            }
            KeyCode::Backspace => {
                self.palette_query.pop();
                self.palette_cursor.selected = 0;
                self.palette_cursor.scroll = 0;
            }
            KeyCode::Up => {
                let len = self.palette_actions().len();
                if len > 0 {
                    self.palette_cursor.selected = (self.palette_cursor.selected + len - 1) % len;
                }
            }
            KeyCode::Down => {
                let len = self.palette_actions().len();
                if len > 0 {
                    self.palette_cursor.selected = (self.palette_cursor.selected + 1) % len;
                }
            }
            KeyCode::Enter => {
                let actions = self.palette_actions();
                let selected = actions
                    .get(self.palette_cursor.selected)
                    .map(|(action, _)| *action);
                self.palette = false;
                self.palette_query.clear();
                if let Some(action) = selected {
                    return self.run_palette_action(action);
                }
            }
            KeyCode::Char(ch)
                if !key.modifiers.contains(KeyModifiers::CONTROL)
                    && !key.modifiers.contains(KeyModifiers::ALT)
                    && !ch.is_control() =>
            {
                self.palette_query.push(ch);
                self.palette_cursor.selected = 0;
                self.palette_cursor.scroll = 0;
            }
            _ => {}
        }
        Ok(false)
    }

    fn run_palette_action(&mut self, action: PaletteAction) -> io::Result<bool> {
        match action {
            PaletteAction::Save => self.save(),
            PaletteAction::Refresh => self.refresh(),
            PaletteAction::TogglePreviewAddons => self.toggle_preview_addons(),
            PaletteAction::Open(menu) => self.open_menu(menu),
            PaletteAction::Logo => self.open_menu(Menu::Logo),
            PaletteAction::CustomX => self.open_menu(Menu::CustomX),
            PaletteAction::Advanced => self.open_menu(Menu::Advanced),
            PaletteAction::Help => self.show_help = true,
            PaletteAction::Quit => return self.request_quit(),
        }
        Ok(false)
    }

    fn open_menu(&mut self, menu: Menu) {
        self.menu = menu;
        self.filter.clear();
        self.filter_edit = false;
        self.reset_menu_cursor(menu);
        self.status = menu.title().to_string();
    }

    fn reset_menu_cursor(&mut self, menu: Menu) {
        match menu {
            Menu::Main => self.main_cursor = Default::default(),
            Menu::Modules => self.module_cursor = Default::default(),
            Menu::Share => self.share_cursor = Default::default(),
            Menu::Plugins => self.plugin_cursor = Default::default(),
            Menu::Effects => self.effect_cursor = Default::default(),
            Menu::Extensions => self.extension_cursor = Default::default(),
            Menu::Commands => self.command_cursor = Default::default(),
            Menu::Layers => self.layer_cursor = Default::default(),
            Menu::LayerDetail
            | Menu::PluginDetail
            | Menu::EffectDetail
            | Menu::ExtensionDetail
            | Menu::ModuleDetail => self.detail_cursor = Default::default(),
            Menu::Resources => self.resource_cursor = Default::default(),
            Menu::Logo => self.logo_cursor = Default::default(),
            Menu::CustomX => self.custom_cursor = Default::default(),
            Menu::Advanced => self.advanced_cursor = Default::default(),
        }
    }

    fn refresh(&mut self) {
        self.cache.refresh();
        self.status = "refreshing system data...".to_string();
    }

    fn request_quit(&mut self) -> io::Result<bool> {
        if self.is_dirty() {
            self.pending_confirm = Some(ConfirmAction::Quit);
            self.status = "unsaved changes: q/y discard, esc cancel".to_string();
            Ok(false)
        } else {
            Ok(true)
        }
    }

    fn handle_confirm(&mut self, action: ConfirmAction, key: KeyEvent) -> bool {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            self.pending_confirm = None;
            self.status = "cancelled".to_string();
            return false;
        }
        match key.code {
            KeyCode::Char('y') | KeyCode::Char('Y') | KeyCode::Char('q') | KeyCode::Enter => {
                self.pending_confirm = None;
                match action {
                    ConfirmAction::Quit => true,
                    ConfirmAction::DiscardRoute => {
                        if let Some(snapshot) = self.route_stack.pop() {
                            self.restore(snapshot);
                        } else {
                            self.status = "no route to discard".to_string();
                        }
                        false
                    }
                }
            }
            KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => {
                self.pending_confirm = None;
                self.status = "cancelled".to_string();
                false
            }
            KeyCode::Char('s') => {
                self.pending_confirm = None;
                self.save();
                false
            }
            _ => false,
        }
    }

    fn go_back(&mut self) {
        match self.menu {
            Menu::ModuleDetail => {
                self.menu = Menu::Modules;
                self.detail_module = None;
                self.status = "modules".to_string();
            }
            Menu::PluginDetail => {
                self.menu = Menu::Plugins;
                self.detail_addon = None;
                self.status = "plugins".to_string();
            }
            Menu::EffectDetail => {
                self.menu = Menu::Effects;
                self.detail_addon = None;
                self.status = "effects".to_string();
            }
            Menu::ExtensionDetail => {
                self.menu = Menu::Extensions;
                self.detail_addon = None;
                self.status = "extensions".to_string();
            }
            Menu::LayerDetail => {
                self.menu = Menu::Layers;
                self.detail_addon = None;
                self.status = "layers".to_string();
            }
            Menu::Resources => {
                self.menu = Menu::Extensions;
                self.resources.clear();
                self.status = "extensions".to_string();
            }
            _ => {
                self.menu = Menu::Main;
                self.status = "options".to_string();
            }
        }
    }

    fn move_selection(&mut self, delta: isize) {
        let len = self.active_len() as isize;
        if len == 0 {
            return;
        }
        let cursor = self.cursor();
        cursor.selected = (cursor.selected as isize + delta).rem_euclid(len) as usize;
    }

    fn activate_main(&mut self) {
        let Some(field) = fields::FIELDS.get(self.main_cursor.selected).copied() else {
            return;
        };
        match field {
            Field::Modules => {
                self.menu = Menu::Modules;
                self.module_cursor.selected = 0;
                self.status = "modules: space toggles main, h toggles share".to_string();
            }
            Field::Share => {
                self.menu = Menu::Share;
                self.share_cursor.selected = 0;
                self.status = "share: space toggles share visibility".to_string();
            }
            Field::Plugins => {
                self.menu = Menu::Plugins;
                self.plugin_cursor.selected = 0;
                self.status = "plugins: space toggles activation, enter options".to_string();
            }
            Field::Effects => {
                self.menu = Menu::Effects;
                self.effect_cursor.selected = 0;
                self.status = "effects: space toggles activation, enter options".to_string();
            }
            Field::Extensions => {
                self.menu = Menu::Extensions;
                self.extension_cursor.selected = 0;
                self.status = "extensions: space activates, enter resources, e options".to_string();
            }
            Field::Commands => {
                self.menu = Menu::Commands;
                self.command_cursor.selected = 0;
                self.status = "commands: listing; enter/d runs the describe operation".to_string();
            }
            Field::Layers => {
                self.menu = Menu::Layers;
                self.layer_cursor.selected = 0;
                self.status = "layers: listing; enter/d runs the describe operation".to_string();
            }
            Field::Logo => {
                self.menu = Menu::Logo;
                self.logo_cursor.selected = 0;
                self.status = "logo: enter edits, left/right cycles choices".to_string();
            }
            Field::CustomX => {
                self.menu = Menu::CustomX;
                self.custom_cursor.selected = 0;
                self.status = "custom_x: enter edits a field".to_string();
            }
            Field::Advanced => {
                self.menu = Menu::Advanced;
                self.advanced_cursor.selected = 0;
                self.status = "advanced: enter edits or toggles".to_string();
            }
            _ => self.adjust_main(1),
        }
    }

    fn adjust_main(&mut self, delta: isize) {
        let Some(field) = fields::FIELDS.get(self.main_cursor.selected).copied() else {
            return;
        };
        match field {
            Field::Layout => {
                let index = crate::ui::LAYOUT_NAMES
                    .iter()
                    .position(|name| *name == self.layout);
                let len = crate::ui::LAYOUT_NAMES.len() as isize;
                let next = match index {
                    Some(index) => (index as isize + delta).rem_euclid(len) as usize,
                    None if delta < 0 => (len - 1) as usize,
                    None => 0,
                };
                self.layout = crate::ui::LAYOUT_NAMES[next].to_string();
                self.layout_touched = true;
                self.status = format!("layout: {}", self.layout);
            }
            Field::Theme => self.adjust_theme(delta),
            Field::ShowKeys => {
                self.show_keys = !self.show_keys;
                self.show_keys_touched = true;
                self.status = format!("show_keys: {}", on_off(self.show_keys));
            }
            Field::ShowColors => {
                self.show_colors = !self.show_colors;
                self.show_colors_touched = true;
                self.status = format!("show_colors: {}", on_off(self.show_colors));
            }
            Field::PreviewAddons => self.toggle_preview_addons(),
            Field::Modules
            | Field::Share
            | Field::Plugins
            | Field::Effects
            | Field::Extensions
            | Field::Commands
            | Field::Layers
            | Field::Logo
            | Field::CustomX
            | Field::Advanced => self.activate_main(),
        }
    }

    fn adjust_theme(&mut self, delta: isize) {
        let mut choices: Vec<Option<String>> = vec![None];
        for name in self.theme_choices() {
            if !choices
                .iter()
                .any(|choice| choice.as_deref() == Some(&name))
            {
                choices.push(Some(name));
            }
        }
        if let Some(current) = &self.theme
            && !choices
                .iter()
                .any(|choice| choice.as_deref() == Some(current))
        {
            choices.push(Some(current.clone()));
        }
        let index = choices.iter().position(|choice| choice == &self.theme);
        let len = choices.len() as isize;
        let next = match index {
            Some(index) => (index as isize + delta).rem_euclid(len) as usize,
            None if delta < 0 => (len - 1) as usize,
            None => 0,
        };
        self.theme = choices[next].clone();
        self.theme_touched = true;
        let mut effective = self.base.clone();
        apply_theme_to_config(&mut effective, self.theme.as_deref());
        if let Some(layout) = effective.layout {
            self.layout = layout;
        } else {
            self.layout = self
                .base
                .layout
                .clone()
                .unwrap_or_else(|| "default".to_string());
        }
        self.show_colors = effective.show_colors;
        self.status = format!("theme: {}", super::menu::theme_label(&self.theme));
    }

    fn toggle_preview_addons(&mut self) {
        self.preview_addons = !self.preview_addons;
        self.cache.invalidate_info(false);
        self.status = if self.preview_addons {
            "preview_addons: on (info plugins may run; providers, effects and animations stay off)"
                .to_string()
        } else {
            "preview_addons: off (core-only preview)".to_string()
        };
    }

    fn toggle_active(&mut self) {
        if self.active_len() == 0 {
            self.status = "no matches".to_string();
            return;
        }
        let selected = self.selected_real_index();
        match self.menu {
            Menu::Modules => {
                let Some(row) = self.modules.rows().get(selected).cloned() else {
                    return;
                };
                let Some(key) = row.key else {
                    self.status = "use e to rename or o to dissolve this group".to_string();
                    return;
                };
                let was_enabled = self.modules.is_enabled(&key);
                self.modules.toggle(&key);
                let now_enabled = self.modules.is_enabled(&key);
                if let Some(name) = key.strip_prefix("plugin:") {
                    self.sync_plugin_activation(name, now_enabled);
                } else {
                    let _ = was_enabled;
                }
                let state = if now_enabled { "shown" } else { "hidden" };
                self.status = format!("{key}: {state}");
            }
            Menu::Share => {
                let Some(key) = self.module_keys.get(selected).cloned() else {
                    return;
                };
                self.toggle_share_key(&key);
            }
            Menu::Plugins => {
                let Some(item) = self.addons.plugins.get(selected).cloned() else {
                    return;
                };
                let was_active = self.plugin_is_active(&item.name);
                let module = format!("plugin:{}", item.name);
                if was_active {
                    if self.addons.plugin_active(&item.name) {
                        self.addons.toggle_plugin(&item);
                    }
                    self.modules.set_plugin(&module, false);
                } else {
                    if !self.addons.plugin_active(&item.name) {
                        self.addons.toggle_plugin(&item);
                    }
                    if item.kind != "logo_animation" {
                        self.modules.set_plugin(&module, true);
                    }
                }
                self.cache.invalidate_info(false);
                self.status = format!(
                    "plugin {}: {} (preview_addons {})",
                    item.name,
                    if was_active { "disabled" } else { "enabled" },
                    on_off(self.preview_addons)
                );
            }
            Menu::Effects => {
                let Some(item) = self.addons.effects.get(selected).cloned() else {
                    return;
                };
                let was_active = self.addons.effect_active(&item.name);
                self.addons.toggle_effect(&item.name);
                self.status = format!(
                    "effect {}: {} (effects never run in preview)",
                    item.name,
                    if was_active { "disabled" } else { "enabled" }
                );
            }
            Menu::Extensions => {
                let Some(item) = self.addons.extensions.get(selected).cloned() else {
                    return;
                };
                let was_active = self.addons.extension_active(&item.name);
                self.addons.toggle_extension(&item.name);
                self.status = format!(
                    "extension {}: {} (providers not run in preview)",
                    item.name,
                    if was_active { "disabled" } else { "enabled" }
                );
            }
            Menu::Main
            | Menu::ModuleDetail
            | Menu::PluginDetail
            | Menu::EffectDetail
            | Menu::ExtensionDetail
            | Menu::LayerDetail
            | Menu::Commands
            | Menu::Layers
            | Menu::Resources
            | Menu::Logo
            | Menu::CustomX
            | Menu::Advanced => {}
        }
    }

    fn sync_plugin_activation(&mut self, name: &str, enabled: bool) {
        let item = self
            .addons
            .plugins
            .iter()
            .find(|item| item.name == name)
            .cloned()
            .unwrap_or_else(|| AddonItem {
                name: name.to_string(),
                kind: "info_provider".to_string(),
                description: None,
            });
        if self.addons.plugin_active(name) != enabled {
            self.addons.toggle_plugin(&item);
        }
        self.cache.invalidate_info(false);
    }

    fn open_addon_detail(&mut self, target: AddonTarget) {
        if self.active_len() == 0 {
            self.status = "no matches".to_string();
            return;
        }
        let index = match target {
            AddonTarget::Layer => self.selected_real_index(),
            _ => self.selected_real_index(),
        };
        let exists = match target {
            AddonTarget::Plugin => index < self.addons.plugins.len(),
            AddonTarget::Effect => index < self.addons.effects.len(),
            AddonTarget::Extension => index < self.addons.extensions.len(),
            AddonTarget::Layer => index < self.addons.layers.len(),
        };
        if !exists {
            return;
        }
        self.detail_addon = Some((target, index));
        self.menu = match target {
            AddonTarget::Plugin => Menu::PluginDetail,
            AddonTarget::Effect => Menu::EffectDetail,
            AddonTarget::Extension => Menu::ExtensionDetail,
            AddonTarget::Layer => Menu::LayerDetail,
        };
        self.detail_cursor.selected = 0;
        self.status = "enter edits; toggle fields with space".to_string();
    }

    fn open_resources(&mut self) {
        if self.active_len() == 0 {
            self.status = "no matches".to_string();
            return;
        }
        let selected = self.selected_real_index();
        let Some(item) = self.addons.extensions.get(selected).cloned() else {
            return;
        };
        let provider = self
            .addons
            .providers
            .iter()
            .find(|provider| provider.extension == item.name)
            .cloned()
            .unwrap_or_else(|| crate::config::ConfigProviderConfig {
                extension: item.name.clone(),
                ..crate::config::ConfigProviderConfig::default()
            });
        let current = serde_json::to_value(&self.base).unwrap_or(serde_json::Value::Null);
        match crate::extensions::describe_config_provider(&provider, &current) {
            Ok(resources) if resources.is_empty() => {
                self.status = format!("{} exposes no editable resources", item.name);
            }
            Ok(resources) => {
                self.resources = resources;
                self.resource_extension = Some(item.name.clone());
                self.menu = Menu::Resources;
                self.resource_cursor.selected = 0;
                self.status = format!("{} resources: enter edits", item.name);
            }
            Err(err) => self.status = format!("describe failed: {err}"),
        }
    }

    fn open_resource(&mut self) {
        if self.active_len() == 0 {
            self.status = "no matches".to_string();
            return;
        }
        let selected = self.selected_real_index();
        let Some(resource) = self.resources.get(selected).cloned() else {
            return;
        };
        if !resource.writable {
            self.status = format!("{} is read-only", resource.name);
            return;
        }
        let path = crate::ui::expand_path(&resource.path);
        if !path.is_file() {
            self.status = format!("resource not found: {}", path.display());
            return;
        }
        self.route_stack.push(self.snapshot());
        self.load_context(path.clone());
        self.status = format!("editing {} · esc returns", path.display());
    }

    fn open_module(&mut self) {
        let Some(row) = self.selected_row() else {
            return;
        };
        if row.is_group() {
            self.start_group_editor(&row, false);
            return;
        }
        let Some(key) = row.key else {
            return;
        };
        self.detail_module = Some(key.clone());
        self.menu = Menu::ModuleDetail;
        self.detail_cursor.selected = 0;
        self.status = format!("style {key}: enter edits a field");
    }

    fn start_editor(&mut self) {
        match self.menu {
            Menu::ModuleDetail => {
                let Some(module) = self.detail_module.clone() else {
                    return;
                };
                let Some(field) = StyleField::ALL.get(self.detail_cursor.selected).copied() else {
                    return;
                };
                let buffer = self.style.get(&module, field);
                self.editor = Some(Editor::new(EditorTarget::Style { module, field }, buffer));
            }
            Menu::PluginDetail => self.start_addon_editor(AddonTarget::Plugin),
            Menu::EffectDetail => self.start_addon_editor(AddonTarget::Effect),
            Menu::ExtensionDetail => self.start_addon_editor(AddonTarget::Extension),
            Menu::LayerDetail => {
                let Some((_, index)) = self.detail_addon else {
                    return;
                };
                let Some(field) = LayerField::ALL.get(self.detail_cursor.selected).copied() else {
                    return;
                };
                if matches!(field, LayerField::PreFetch | LayerField::PostRender) {
                    let _ = self.addons.toggle_layer_field(index, field);
                    self.status = format!(
                        "{}: {}",
                        field.label(),
                        self.addons.layer_option(index, field)
                    );
                    return;
                }
                let buffer = self.addons.layer_option(index, field);
                self.editor = Some(Editor::new(EditorTarget::Layer { index, field }, buffer));
            }
            Menu::Logo => {
                let Some(field) = LogoField::ALL.get(self.logo_cursor.selected).copied() else {
                    return;
                };
                self.editor = Some(Editor::new(
                    EditorTarget::Logo(field),
                    self.draft.logo_text(field),
                ));
            }
            Menu::CustomX => {
                let Some(field) = CustomXField::ALL.get(self.custom_cursor.selected).copied()
                else {
                    return;
                };
                self.editor = Some(Editor::new(
                    EditorTarget::CustomX(field),
                    self.draft.custom_x_text(field),
                ));
            }
            Menu::Advanced => {
                let Some(field) = AdvancedField::ALL
                    .get(self.advanced_cursor.selected)
                    .copied()
                else {
                    return;
                };
                self.editor = Some(Editor::new(
                    EditorTarget::Advanced(field),
                    self.draft.advanced_text(field),
                ));
            }
            _ => return,
        }
        self.status = "type value: enter saves, esc cancels".to_string();
    }

    fn start_addon_editor(&mut self, target: AddonTarget) {
        let Some((current, index)) = self.detail_addon else {
            return;
        };
        if current != target {
            return;
        }
        let (fields, buffer): (&'static [AddonField], String) = match target {
            AddonTarget::Plugin => {
                let fields = self.addons.plugin_fields(index);
                let Some(field) = fields.get(self.detail_cursor.selected).copied() else {
                    return;
                };
                (fields, self.addons.plugin_option(index, field))
            }
            AddonTarget::Effect => {
                let Some(field) = AddonField::EFFECT.get(self.detail_cursor.selected).copied()
                else {
                    return;
                };
                (&AddonField::EFFECT, self.addons.effect_option(index, field))
            }
            AddonTarget::Extension => {
                let Some(field) = AddonField::EXTENSION
                    .get(self.detail_cursor.selected)
                    .copied()
                else {
                    return;
                };
                (
                    &AddonField::EXTENSION,
                    self.addons.extension_option(index, field),
                )
            }
            AddonTarget::Layer => return,
        };
        let Some(field) = fields.get(self.detail_cursor.selected).copied() else {
            return;
        };
        self.editor = Some(Editor::new(
            EditorTarget::Addon {
                target,
                index,
                field,
            },
            buffer,
        ));
    }

    fn activate_detail(&mut self) {
        match self.menu {
            Menu::Advanced => {
                let Some(field) = AdvancedField::ALL
                    .get(self.advanced_cursor.selected)
                    .copied()
                else {
                    return;
                };
                if fields::ConfigDraft::advanced_is_toggle(field) {
                    self.draft.cycle_advanced(field, 1);
                    self.status = format!("{}: {}", field.label(), self.draft.advanced_text(field));
                } else {
                    self.start_editor();
                }
            }
            Menu::PluginDetail => {
                let Some((AddonTarget::Plugin, index)) = self.detail_addon else {
                    return;
                };
                let fields = self.addons.plugin_fields(index);
                let Some(field) = fields.get(self.detail_cursor.selected).copied() else {
                    return;
                };
                if field == AddonField::Loop {
                    let _ = self.addons.toggle_plugin_option(index, field);
                    self.status = format!(
                        "{}: {}",
                        field.label(),
                        self.addons.plugin_option(index, field)
                    );
                } else {
                    self.start_editor();
                }
            }
            Menu::LayerDetail => {
                let Some((_, index)) = self.detail_addon else {
                    return;
                };
                let Some(field) = LayerField::ALL.get(self.detail_cursor.selected).copied() else {
                    return;
                };
                if matches!(field, LayerField::PreFetch | LayerField::PostRender) {
                    let _ = self.addons.toggle_layer_field(index, field);
                    self.status = format!(
                        "{}: {}",
                        field.label(),
                        self.addons.layer_option(index, field)
                    );
                } else {
                    self.start_editor();
                }
            }
            Menu::EffectDetail | Menu::ExtensionDetail => self.start_editor(),
            Menu::Logo | Menu::CustomX => self.start_editor(),
            _ => {}
        }
    }

    fn adjust_detail(&mut self, delta: isize) {
        match self.menu {
            Menu::Logo => {
                let Some(field) = LogoField::ALL.get(self.logo_cursor.selected).copied() else {
                    return;
                };
                self.draft.cycle_logo(field, delta);
                self.status = format!("{}: {}", field.label(), self.draft.logo_text(field));
            }
            Menu::Advanced => {
                let Some(field) = AdvancedField::ALL
                    .get(self.advanced_cursor.selected)
                    .copied()
                else {
                    return;
                };
                self.draft.cycle_advanced(field, delta);
                self.status = format!("{}: {}", field.label(), self.draft.advanced_text(field));
            }
            Menu::PluginDetail => {
                let Some((AddonTarget::Plugin, index)) = self.detail_addon else {
                    return;
                };
                let fields = self.addons.plugin_fields(index);
                let Some(field) = fields.get(self.detail_cursor.selected).copied() else {
                    return;
                };
                if field == AddonField::Loop {
                    let _ = self.addons.toggle_plugin_option(index, field);
                    self.status = format!(
                        "{}: {}",
                        field.label(),
                        self.addons.plugin_option(index, field)
                    );
                }
            }
            Menu::LayerDetail => {
                let Some((AddonTarget::Layer, index)) = self.detail_addon else {
                    return;
                };
                let Some(field) = LayerField::ALL.get(self.detail_cursor.selected).copied() else {
                    return;
                };
                if matches!(field, LayerField::PreFetch | LayerField::PostRender) {
                    let _ = self.addons.toggle_layer_field(index, field);
                    self.status = format!(
                        "{}: {}",
                        field.label(),
                        self.addons.layer_option(index, field)
                    );
                }
            }
            _ => {}
        }
    }

    fn handle_editor(&mut self, key: KeyEvent) {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        let alt = key.modifiers.contains(KeyModifiers::ALT);
        let Some(editor) = &mut self.editor else {
            return;
        };
        if ctrl {
            match key.code {
                KeyCode::Char('a') => editor.home(),
                KeyCode::Char('e') => editor.end(),
                KeyCode::Char('u') => editor.kill_to_start(),
                KeyCode::Char('w') => editor.delete_word_back(),
                KeyCode::Char('z') => editor.undo(),
                KeyCode::Char('y') => editor.redo(),
                _ => {}
            }
            return;
        }
        if alt {
            return;
        }
        match key.code {
            KeyCode::Enter => {
                let target = editor.target.clone();
                let buffer = editor.buffer.clone();
                match self.apply_editor(target, &buffer) {
                    Ok(status) => {
                        self.editor = None;
                        self.status = status;
                    }
                    Err(err) => {
                        self.status = format!("{err}; edit kept, esc cancels");
                    }
                }
            }
            KeyCode::Esc => {
                self.editor = None;
                self.status = "edit cancelled".to_string();
            }
            KeyCode::Backspace => editor.backspace(),
            KeyCode::Delete => editor.delete(),
            KeyCode::Left => editor.move_left(),
            KeyCode::Right => editor.move_right(),
            KeyCode::Home => editor.home(),
            KeyCode::End => editor.end(),
            KeyCode::Char(ch) if !ch.is_control() => editor.insert_char(ch),
            _ => {}
        }
    }

    fn apply_editor(&mut self, target: EditorTarget, buffer: &str) -> Result<String, String> {
        match target {
            EditorTarget::Style { module, field } => {
                self.style.set(&module, field, buffer);
                Ok(format!("{}: updated", field.label()))
            }
            EditorTarget::Advanced(field) => {
                self.draft.set_advanced_text(field, buffer)?;
                Ok(format!(
                    "{}: {}",
                    field.label(),
                    self.draft.advanced_text(field)
                ))
            }
            EditorTarget::Logo(field) => {
                self.draft.set_logo_text(field, buffer)?;
                Ok(format!(
                    "{}: {}",
                    field.label(),
                    self.draft.logo_text(field)
                ))
            }
            EditorTarget::CustomX(field) => {
                self.draft.set_custom_x_text(field, buffer)?;
                Ok(format!("{}: updated", field.label()))
            }
            EditorTarget::Addon {
                target,
                index,
                field,
            } => {
                match target {
                    AddonTarget::Plugin => self.addons.set_plugin_option(index, field, buffer)?,
                    AddonTarget::Effect => self.addons.set_effect_option(index, field, buffer)?,
                    AddonTarget::Extension => {
                        self.addons.set_extension_option(index, field, buffer)?
                    }
                    AddonTarget::Layer => {
                        return Err("layer fields use the layer editor".to_string());
                    }
                }
                Ok(format!("{}: updated", field.label()))
            }
            EditorTarget::Layer { index, field } => {
                self.addons.set_layer_option(index, field, buffer)?;
                Ok(format!(
                    "{}: updated (preview disabled for layer hooks)",
                    field.label()
                ))
            }
            EditorTarget::GroupTitle { path, create } => {
                let title = buffer.trim();
                if title.is_empty() {
                    return Err("group title must not be empty".to_string());
                }
                let changed = if create {
                    self.modules.create_group(&path, title.to_string())
                } else {
                    self.modules.rename_group(&path, title.to_string())
                };
                if !changed {
                    return Err("group changed on disk".to_string());
                }
                self.module_keys = self.modules.field_keys(&self.share_hide);
                Ok(format!("group: {title}"))
            }
        }
    }

    fn selected_row(&self) -> Option<ModuleRow> {
        let rows = self.modules.rows();
        let real = if self.menu == Menu::Modules {
            self.filtered_indices()
                .get(self.module_cursor.selected)
                .copied()?
        } else {
            self.module_cursor.selected
        };
        rows.get(real).cloned()
    }

    fn move_module(&mut self, delta: isize) {
        let Some(row) = self.selected_row() else {
            return;
        };
        let moved = if delta < 0 {
            self.modules.move_up(&row.path)
        } else {
            self.modules.move_down(&row.path)
        };
        if !moved {
            self.status = "cannot move further".to_string();
            return;
        }
        self.module_keys = self.modules.field_keys(&self.share_hide);
        let len = self.modules.rows().len();
        self.module_cursor.selected = (self.module_cursor.selected as isize + delta)
            .clamp(0, len.saturating_sub(1) as isize)
            as usize;
        self.status = format!("{}: moved", row.label());
    }

    fn create_group_from_selected(&mut self) {
        let Some(row) = self.selected_row() else {
            return;
        };
        if row.is_group() {
            self.status = "select a module to wrap in a new group".to_string();
            return;
        }
        self.start_group_editor(&row, true);
    }

    fn rename_selected_group(&mut self) {
        let Some(row) = self.selected_row() else {
            return;
        };
        if !row.is_group() {
            self.status = "select a group row to rename".to_string();
            return;
        }
        self.start_group_editor(&row, false);
    }

    fn start_group_editor(&mut self, row: &ModuleRow, create: bool) {
        self.editor = Some(Editor::new(
            EditorTarget::GroupTitle {
                path: row.path.clone(),
                create,
            },
            if create {
                String::new()
            } else {
                row.title.clone().unwrap_or_default()
            },
        ));
        self.status = if create {
            "new group title: enter saves, esc cancels".to_string()
        } else {
            "rename group: enter saves, esc cancels".to_string()
        };
    }

    fn indent_selected(&mut self) {
        let Some(row) = self.selected_row() else {
            return;
        };
        if row.is_group() {
            self.status = "select a module to move into the previous group".to_string();
            return;
        }
        if !self.modules.indent(&row.path) {
            self.status = "no previous group at this level".to_string();
            return;
        }
        self.module_keys = self.modules.field_keys(&self.share_hide);
        self.focus_module(row.key.as_deref());
        self.status = format!("{}: moved into previous group", row.label());
    }

    fn outdent_or_dissolve_selected(&mut self) {
        let Some(row) = self.selected_row() else {
            return;
        };
        let changed = if row.is_group() {
            self.modules.dissolve_group(&row.path)
        } else {
            self.modules.outdent(&row.path)
        };
        if !changed {
            self.status = "cannot move out of the current group".to_string();
            return;
        }
        self.module_keys = self.modules.field_keys(&self.share_hide);
        self.focus_module(row.key.as_deref());
        self.status = if row.is_group() {
            "group dissolved".to_string()
        } else {
            format!("{}: moved out of group", row.label())
        };
    }

    fn focus_module(&mut self, key: Option<&str>) {
        let Some(key) = key else {
            return;
        };
        let rows = self.modules.rows();
        if let Some(real) = rows.iter().position(|row| row.key.as_deref() == Some(key)) {
            let indices = self.filtered_indices();
            self.module_cursor.selected = indices
                .iter()
                .position(|index| *index == real)
                .unwrap_or(real);
        }
    }

    fn describe_layer(&mut self) {
        if self.active_len() == 0 {
            self.status = "no matches".to_string();
            return;
        }
        let selected = self.selected_real_index();
        let Some(item) = self.addons.layers.get(selected).cloned() else {
            return;
        };
        self.status = match crate::layers::describe_layer(&item.name) {
            Ok(description) => {
                let hooks = if description.hooks.is_empty() {
                    "none".to_string()
                } else {
                    description.hooks.join(", ")
                };
                let commands = if description.commands.is_empty() {
                    item.name.clone()
                } else {
                    description
                        .commands
                        .iter()
                        .map(|command| command.name.clone())
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                format!(
                    "{} {}: {} (commands: {}; hooks: {})",
                    description.name, description.version, description.description, commands, hooks
                )
            }
            Err(err) => format!("{}: {}", item.name, err),
        };
    }

    fn describe_command(&mut self) {
        if self.active_len() == 0 {
            self.status = "no matches".to_string();
            return;
        }
        let selected = self.selected_real_index();
        let Some(item) = self.addons.commands.get(selected).cloned() else {
            return;
        };
        self.status = match crate::commands::describe_command(&item.name) {
            Ok(description) if !description.description.is_empty() => {
                let version = if description.version.is_empty() {
                    String::new()
                } else {
                    format!(" {}", description.version)
                };
                format!(
                    "{}{version}: {} (describe; usage: {})",
                    description.name,
                    description.description,
                    if description.usage.is_empty() {
                        item.name.as_str()
                    } else {
                        description.usage.as_str()
                    }
                )
            }
            Ok(_) => match item.description {
                Some(description) if !description.is_empty() => {
                    format!("{}: {description}", item.name)
                }
                _ => format!("{}: describe returned no description", item.name),
            },
            Err(err) => match item.description {
                Some(description) if !description.is_empty() => {
                    format!("{}: {description} (describe failed: {err})", item.name)
                }
                _ => format!("{}: describe failed: {err}", item.name),
            },
        };
    }

    fn toggle_share_selected(&mut self) {
        let key = if self.menu == Menu::Modules {
            self.selected_row().and_then(|row| row.key)
        } else if self.active_len() == 0 {
            None
        } else {
            let selected = self.selected_real_index();
            self.module_keys.get(selected).cloned()
        };
        if let Some(key) = key {
            self.toggle_share_key(&key);
        }
    }

    fn toggle_share_key(&mut self, key: &str) {
        if self.share_hide.iter().any(|pattern| pattern == key) {
            self.share_hide.retain(|pattern| pattern != key);
            if share::is_hidden(key, &self.share_hide) {
                self.status = format!("{key}: still hidden by defaults/wildcards");
            } else {
                self.status = format!("{key}: visible in share mode");
            }
        } else if share::is_hidden(key, &self.share_hide) {
            self.status = format!("{key}: hidden by built-in policy or wildcard");
        } else {
            self.share_hide.push(key.to_string());
            self.status = format!("{key}: hidden in share mode");
        }
    }
}
