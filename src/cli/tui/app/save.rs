//! Persisting the current TUI selection to the config file.

use super::App;
use crate::cli::tui::save as tui_save;

impl App {
    pub(super) fn save(&mut self) {
        let modules = self.modules.save_modules();
        let modules_changed =
            serde_json::to_value(&modules).ok() != serde_json::to_value(&self.base.modules).ok();
        let share_changed = self.share_hide != self.base.share_hide;
        let mut extra = self.addons.extras(&self.base);
        extra.extend(self.style.extras(&self.base));
        match tui_save::save(
            &self.config_path,
            &self.layout,
            self.theme.as_deref(),
            self.show_keys,
            self.show_colors,
            modules_changed.then_some(&modules),
            share_changed.then_some(&self.share_hide),
            &extra,
        ) {
            Ok(()) => {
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
