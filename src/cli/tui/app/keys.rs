//! Keyboard handling and option activation.

use super::App;
use super::menu::on_off;
use crate::cli::share;
use crate::cli::tui::fields::{
    self, AddonField, AddonTarget, AdvancedField, CustomXField, Editor, EditorTarget, Field,
    LogoField, Menu,
};
use crate::cli::tui::modules::ModuleRow;
use crate::cli::tui::style::StyleField;
use crate::config::apply_theme_to_config;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::io;

impl App {
    pub(super) fn handle_key(&mut self, key: KeyEvent) -> io::Result<bool> {
        if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
            return Ok(true);
        }
        if self.editor.is_some() {
            self.handle_editor(key);
            return Ok(false);
        }
        match key.code {
            KeyCode::Char('q') => return Ok(true),
            KeyCode::Esc => {
                if self.menu == Menu::Main {
                    if let Some(snapshot) = self.route_stack.pop() {
                        self.restore(snapshot);
                    } else {
                        return Ok(true);
                    }
                } else {
                    self.go_back();
                }
            }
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
                | Menu::Logo
                | Menu::CustomX
                | Menu::Advanced => self.activate_detail(),
                Menu::Commands => self.describe_command(),
                Menu::Layers => self.describe_layer(),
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
                Menu::Layers => self.describe_layer(),
                Menu::Resources => self.open_resource(),
                Menu::PluginDetail
                | Menu::EffectDetail
                | Menu::ExtensionDetail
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
            KeyCode::Char('r') => {
                self.cache.reset();
                self.status = "refreshing system data...".to_string();
            }
            _ => {}
        }
        Ok(false)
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
        let choices = self.theme_choices();
        if choices.is_empty() {
            self.status = "no themes installed".to_string();
            return;
        }
        let index = self
            .theme
            .as_ref()
            .and_then(|theme| choices.iter().position(|choice| choice == theme));
        let len = choices.len() as isize;
        let next = match index {
            Some(index) => (index as isize + delta).rem_euclid(len) as usize,
            None if delta < 0 => (len - 1) as usize,
            None => 0,
        };
        self.theme = Some(choices[next].clone());
        self.theme_touched = true;
        let mut effective = self.base.clone();
        apply_theme_to_config(&mut effective, self.theme.as_deref());
        if let Some(layout) = effective.layout {
            self.layout = layout;
        }
        self.show_colors = effective.show_colors;
        self.status = format!("theme: {}", choices[next]);
    }

    fn toggle_preview_addons(&mut self) {
        self.preview_addons = !self.preview_addons;
        self.cache.reset();
        self.status = if self.preview_addons {
            "preview_addons: on (info plugins may run; providers, effects and animations stay off)"
                .to_string()
        } else {
            "preview_addons: off (core-only preview)".to_string()
        };
    }

    fn toggle_active(&mut self) {
        let selected = self.cursor().selected;
        match self.menu {
            Menu::Modules => {
                let Some(row) = self.modules.rows().get(selected).cloned() else {
                    return;
                };
                let Some(key) = row.key else {
                    self.status = "use e to rename or o to dissolve this group".to_string();
                    return;
                };
                self.modules.toggle(&key);
                let state = if self.modules.is_enabled(&key) {
                    "shown"
                } else {
                    "hidden"
                };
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
                self.cache.reset();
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
            | Menu::Commands
            | Menu::Layers
            | Menu::Resources
            | Menu::Logo
            | Menu::CustomX
            | Menu::Advanced => {}
        }
    }

    fn open_addon_detail(&mut self, target: AddonTarget) {
        let index = match target {
            AddonTarget::Plugin => self.plugin_cursor.selected,
            AddonTarget::Effect => self.effect_cursor.selected,
            AddonTarget::Extension => self.extension_cursor.selected,
        };
        let exists = match target {
            AddonTarget::Plugin => index < self.addons.plugins.len(),
            AddonTarget::Effect => index < self.addons.effects.len(),
            AddonTarget::Extension => index < self.addons.extensions.len(),
        };
        if !exists {
            return;
        }
        self.detail_addon = Some((target, index));
        self.menu = match target {
            AddonTarget::Plugin => Menu::PluginDetail,
            AddonTarget::Effect => Menu::EffectDetail,
            AddonTarget::Extension => Menu::ExtensionDetail,
        };
        self.detail_cursor.selected = 0;
        self.status = "enter edits; loop fields toggle with space".to_string();
    }

    fn open_resources(&mut self) {
        let Some(item) = self
            .addons
            .extensions
            .get(self.extension_cursor.selected)
            .cloned()
        else {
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
        let Some(resource) = self.resources.get(self.resource_cursor.selected).cloned() else {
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
                self.editor = Some(Editor {
                    target: EditorTarget::Style { module, field },
                    buffer,
                });
            }
            Menu::PluginDetail => self.start_addon_editor(AddonTarget::Plugin),
            Menu::EffectDetail => self.start_addon_editor(AddonTarget::Effect),
            Menu::ExtensionDetail => self.start_addon_editor(AddonTarget::Extension),
            Menu::Logo => {
                let Some(field) = LogoField::ALL.get(self.logo_cursor.selected).copied() else {
                    return;
                };
                self.editor = Some(Editor {
                    target: EditorTarget::Logo(field),
                    buffer: self.draft.logo_text(field),
                });
            }
            Menu::CustomX => {
                let Some(field) = CustomXField::ALL.get(self.custom_cursor.selected).copied()
                else {
                    return;
                };
                self.editor = Some(Editor {
                    target: EditorTarget::CustomX(field),
                    buffer: self.draft.custom_x_text(field),
                });
            }
            Menu::Advanced => {
                let Some(field) = AdvancedField::ALL
                    .get(self.advanced_cursor.selected)
                    .copied()
                else {
                    return;
                };
                self.editor = Some(Editor {
                    target: EditorTarget::Advanced(field),
                    buffer: self.draft.advanced_text(field),
                });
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
            AddonTarget::Effect => (
                &AddonField::EFFECT,
                self.addons
                    .effect_option(index, AddonField::EFFECT[self.detail_cursor.selected]),
            ),
            AddonTarget::Extension => (
                &AddonField::EXTENSION,
                self.addons
                    .extension_option(index, AddonField::EXTENSION[self.detail_cursor.selected]),
            ),
        };
        let Some(field) = fields.get(self.detail_cursor.selected).copied() else {
            return;
        };
        self.editor = Some(Editor {
            target: EditorTarget::Addon {
                target,
                index,
                field,
            },
            buffer,
        });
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
            _ => {}
        }
    }

    fn handle_editor(&mut self, key: KeyEvent) {
        let Some(editor) = &mut self.editor else {
            return;
        };
        match key.code {
            KeyCode::Enter => {
                let target = editor.target.clone();
                let buffer = editor.buffer.clone();
                match self.apply_editor(target.clone(), &buffer) {
                    Ok(status) => {
                        self.editor = None;
                        self.status = status;
                        self.cache.reset();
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
            KeyCode::Backspace => {
                editor.buffer.pop();
            }
            KeyCode::Char(ch) if !key.modifiers.contains(KeyModifiers::CONTROL) => {
                editor.buffer.push(ch);
            }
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
                }
                Ok(format!("{}: updated", field.label()))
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
        self.modules
            .rows()
            .get(self.module_cursor.selected)
            .cloned()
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
        self.editor = Some(Editor {
            target: EditorTarget::GroupTitle {
                path: row.path.clone(),
                create,
            },
            buffer: if create {
                String::new()
            } else {
                row.title.clone().unwrap_or_default()
            },
        });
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
        if let Some(index) = self
            .modules
            .rows()
            .iter()
            .position(|row| row.key.as_deref() == Some(key))
        {
            self.module_cursor.selected = index;
        }
    }

    fn describe_layer(&mut self) {
        let Some(item) = self.addons.layers.get(self.layer_cursor.selected).cloned() else {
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
        let Some(item) = self
            .addons
            .commands
            .get(self.command_cursor.selected)
            .cloned()
        else {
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
        } else {
            self.module_keys.get(self.share_cursor.selected).cloned()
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
