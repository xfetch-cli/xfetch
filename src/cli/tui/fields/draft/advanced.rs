use super::super::targets::AdvancedField;
use super::helpers::{
    bool_option_value, cycle_choice, cycle_tri_state, list_text, list_value, number_option,
    number_value, on_off, optional_string, parse_bool, parse_optional_list, parse_optional_number,
    parse_tri_state, string_value, tri_state,
};
use super::{ConfigDraft, Dirty};
use crate::config::Config;
use serde_json::Value;

impl ConfigDraft {
    pub(crate) fn advanced_text(&self, field: AdvancedField) -> String {
        match field {
            AdvancedField::PaletteStyle => self.palette_style.clone().unwrap_or_default(),
            AdvancedField::KeyWidth => self.key_width.map(|v| v.to_string()).unwrap_or_default(),
            AdvancedField::FooterText => self.footer_text.clone().unwrap_or_default(),
            AdvancedField::OsWslStyle => self.os_wsl_style.clone().unwrap_or_default(),
            AdvancedField::HeaderIcons => list_text(&self.header_icons),
            AdvancedField::Daemon => on_off(self.daemon).to_string(),
            AdvancedField::DaemonMinRows => number_option(self.daemon_min_rows),
            AdvancedField::DaemonLive => on_off(self.daemon_live).to_string(),
            AdvancedField::DaemonLiveRefresh => number_option(self.daemon_live_refresh),
            AdvancedField::DaemonLiveModules => list_text(&self.daemon_live_modules),
            AdvancedField::DaemonLiveReload => on_off(self.daemon_live_reload).to_string(),
            AdvancedField::DisableIpFetching => tri_state(self.disable_ip_fetching).to_string(),
            AdvancedField::DisableCache => tri_state(self.disable_cache).to_string(),
        }
    }

    pub(crate) fn set_advanced_text(
        &mut self,
        field: AdvancedField,
        value: &str,
    ) -> Result<(), String> {
        match field {
            AdvancedField::PaletteStyle => self.palette_style = optional_string(value),
            AdvancedField::KeyWidth => self.key_width = parse_optional_number(value, "key_width")?,
            AdvancedField::FooterText => self.footer_text = optional_string(value),
            AdvancedField::OsWslStyle => self.os_wsl_style = optional_string(value),
            AdvancedField::HeaderIcons => {
                self.header_icons = parse_optional_list(value, "header_icons")?
            }
            AdvancedField::Daemon => self.daemon = parse_bool(value, "daemon")?,
            AdvancedField::DaemonMinRows => {
                self.daemon_min_rows = parse_optional_number(value, "daemon_min_rows")?
            }
            AdvancedField::DaemonLive => self.daemon_live = parse_bool(value, "daemon_live")?,
            AdvancedField::DaemonLiveRefresh => {
                self.daemon_live_refresh = parse_optional_number(value, "daemon_live_refresh")?
            }
            AdvancedField::DaemonLiveModules => {
                self.daemon_live_modules = parse_optional_list(value, "daemon_live_modules")?
            }
            AdvancedField::DaemonLiveReload => {
                self.daemon_live_reload = parse_bool(value, "daemon_live_reload")?
            }
            AdvancedField::DisableIpFetching => {
                self.disable_ip_fetching = parse_tri_state(value, "disable_ip_fetching")?
            }
            AdvancedField::DisableCache => {
                self.disable_cache = parse_tri_state(value, "disable_cache")?
            }
        }
        self.dirty.insert(Dirty::Advanced(field));
        Ok(())
    }

    pub(crate) fn cycle_advanced(&mut self, field: AdvancedField, delta: isize) {
        match field {
            AdvancedField::Daemon => self.daemon = !self.daemon,
            AdvancedField::DaemonLive => self.daemon_live = !self.daemon_live,
            AdvancedField::DaemonLiveReload => self.daemon_live_reload = !self.daemon_live_reload,
            AdvancedField::DisableIpFetching => {
                self.disable_ip_fetching = cycle_tri_state(self.disable_ip_fetching, delta)
            }
            AdvancedField::DisableCache => {
                self.disable_cache = cycle_tri_state(self.disable_cache, delta)
            }
            AdvancedField::PaletteStyle => {
                self.palette_style = cycle_choice(
                    self.palette_style.clone(),
                    &["squares", "circles", "triangles", "lines"],
                    delta,
                )
            }
            AdvancedField::OsWslStyle => {
                self.os_wsl_style = cycle_choice(
                    self.os_wsl_style.clone(),
                    &["off", "minimal", "full"],
                    delta,
                )
            }
            AdvancedField::KeyWidth
            | AdvancedField::FooterText
            | AdvancedField::HeaderIcons
            | AdvancedField::DaemonMinRows
            | AdvancedField::DaemonLiveRefresh
            | AdvancedField::DaemonLiveModules => return,
        }
        self.dirty.insert(Dirty::Advanced(field));
    }

    pub(crate) fn advanced_is_toggle(field: AdvancedField) -> bool {
        matches!(
            field,
            AdvancedField::Daemon
                | AdvancedField::DaemonLive
                | AdvancedField::DaemonLiveReload
                | AdvancedField::DisableIpFetching
                | AdvancedField::DisableCache
        )
    }

    pub(super) fn apply_advanced(&self, config: &mut Config, field: AdvancedField) {
        match field {
            AdvancedField::PaletteStyle => config.palette_style = self.palette_style.clone(),
            AdvancedField::KeyWidth => config.key_width = self.key_width,
            AdvancedField::FooterText => config.footer_text = self.footer_text.clone(),
            AdvancedField::OsWslStyle => config.os_wsl_style = self.os_wsl_style.clone(),
            AdvancedField::HeaderIcons => config.header_icons = self.header_icons.clone(),
            AdvancedField::Daemon => config.daemon = self.daemon,
            AdvancedField::DaemonMinRows => config.daemon_min_rows = self.daemon_min_rows,
            AdvancedField::DaemonLive => config.daemon_live = self.daemon_live,
            AdvancedField::DaemonLiveRefresh => {
                config.daemon_live_refresh = self.daemon_live_refresh
            }
            AdvancedField::DaemonLiveModules => {
                config.daemon_live_modules = self.daemon_live_modules.clone()
            }
            AdvancedField::DaemonLiveReload => config.daemon_live_reload = self.daemon_live_reload,
            AdvancedField::DisableIpFetching => {
                config.disable_ip_fetching = self.disable_ip_fetching
            }
            AdvancedField::DisableCache => config.disable_cache = self.disable_cache,
        }
    }

    pub(super) fn advanced_changed(&self, base: &Config, field: AdvancedField) -> bool {
        match field {
            AdvancedField::PaletteStyle => self.palette_style != base.palette_style,
            AdvancedField::KeyWidth => self.key_width != base.key_width,
            AdvancedField::FooterText => self.footer_text != base.footer_text,
            AdvancedField::OsWslStyle => self.os_wsl_style != base.os_wsl_style,
            AdvancedField::HeaderIcons => self.header_icons != base.header_icons,
            AdvancedField::Daemon => self.daemon != base.daemon,
            AdvancedField::DaemonMinRows => self.daemon_min_rows != base.daemon_min_rows,
            AdvancedField::DaemonLive => self.daemon_live != base.daemon_live,
            AdvancedField::DaemonLiveRefresh => {
                self.daemon_live_refresh != base.daemon_live_refresh
            }
            AdvancedField::DaemonLiveModules => {
                self.daemon_live_modules != base.daemon_live_modules
            }
            AdvancedField::DaemonLiveReload => self.daemon_live_reload != base.daemon_live_reload,
            AdvancedField::DisableIpFetching => {
                self.disable_ip_fetching != base.disable_ip_fetching
            }
            AdvancedField::DisableCache => self.disable_cache != base.disable_cache,
        }
    }

    pub(super) fn advanced_value(&self, field: AdvancedField) -> Value {
        match field {
            AdvancedField::PaletteStyle => string_value(&self.palette_style),
            AdvancedField::KeyWidth => number_value(self.key_width),
            AdvancedField::FooterText => string_value(&self.footer_text),
            AdvancedField::OsWslStyle => string_value(&self.os_wsl_style),
            AdvancedField::HeaderIcons => list_value(&self.header_icons),
            AdvancedField::Daemon => Value::Bool(self.daemon),
            AdvancedField::DaemonMinRows => number_value(self.daemon_min_rows),
            AdvancedField::DaemonLive => Value::Bool(self.daemon_live),
            AdvancedField::DaemonLiveRefresh => number_value(self.daemon_live_refresh),
            AdvancedField::DaemonLiveModules => list_value(&self.daemon_live_modules),
            AdvancedField::DaemonLiveReload => Value::Bool(self.daemon_live_reload),
            AdvancedField::DisableIpFetching => bool_option_value(self.disable_ip_fetching),
            AdvancedField::DisableCache => bool_option_value(self.disable_cache),
        }
    }
}
