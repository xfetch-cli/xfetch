//! Persisting the current TUI selection to the config file.

use super::App;
use crate::cli::tui::save as tui_save;
use serde_json::Value;

impl App {
    fn pending_updates(
        &self,
    ) -> (
        Vec<(&'static str, Value)>,
        Vec<crate::config::ModuleConfig>,
        bool,
        bool,
    ) {
        let modules = self.modules.save_modules();
        let modules_changed =
            serde_json::to_value(&modules).ok() != serde_json::to_value(&self.base.modules).ok();
        let share_changed = self.share_hide != self.base.share_hide;
        let mut updates: Vec<(&'static str, Value)> = Vec::new();
        if self.layout_touched {
            updates.push(("layout", Value::String(self.layout.clone())));
        }
        if self.show_keys_touched {
            updates.push(("show_keys", Value::Bool(self.show_keys)));
        }
        if self.show_colors_touched {
            updates.push(("show_colors", Value::Bool(self.show_colors)));
        }
        if self.theme_touched {
            match &self.theme {
                Some(theme) => updates.push(("theme", Value::String(theme.clone()))),
                None => updates.push(("theme", Value::Null)),
            }
        }
        updates.extend(self.draft.extras(&self.base));
        updates.extend(self.addons.extras(&self.base));
        updates.extend(self.style.extras(&self.base));
        (updates, modules, modules_changed, share_changed)
    }

    pub(super) fn is_dirty(&self) -> bool {
        let (updates, _, modules_changed, share_changed) = self.pending_updates();
        !updates.is_empty() || modules_changed || share_changed
    }

    pub(super) fn save(&mut self) {
        let (updates, modules, modules_changed, share_changed) = self.pending_updates();
        if updates.is_empty() && !modules_changed && !share_changed && self.config_path.exists() {
            self.layout_touched = false;
            self.theme_touched = false;
            self.show_keys_touched = false;
            self.show_colors_touched = false;
            self.status = "no changes to save".to_string();
            return;
        }
        match tui_save::save(
            &self.config_path,
            &updates,
            modules_changed.then_some(&modules),
            share_changed.then_some(&self.share_hide),
        ) {
            Ok(()) => {
                self.base =
                    crate::config::load_config_raw(Some(self.config_path.display().to_string()));
                self.layout_touched = false;
                self.theme_touched = false;
                self.show_keys_touched = false;
                self.show_colors_touched = false;
                self.cache.invalidate_info(false);
                self.status = if self.theme_overrides_visuals() {
                    "saved (active theme may override layout/show_colors)".to_string()
                } else {
                    "saved".to_string()
                };
            }
            Err(err) => self.status = format!("save failed: {err}"),
        }
    }

    fn theme_overrides_visuals(&self) -> bool {
        let Some(name) = &self.theme else {
            return false;
        };
        let Some(path) = crate::config::resolve_theme_path(name) else {
            return false;
        };
        let Ok(text) = std::fs::read_to_string(path) else {
            return false;
        };
        let Ok(value) = crate::config::parse_jsonc_str_strict(&text) else {
            return false;
        };
        value.get("layout").is_some() || value.get("show_colors").is_some()
    }
}
