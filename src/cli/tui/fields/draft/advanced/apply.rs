use super::super::helpers::{bool_option_value, list_value, number_value, string_value};
use super::super::state::ConfigDraft;
use crate::cli::tui::fields::targets::AdvancedField;
use crate::config::Config;
use serde_json::Value;

impl ConfigDraft {
    pub(in crate::cli::tui::fields::draft) fn apply_advanced(
        &self,
        config: &mut Config,
        field: AdvancedField,
    ) {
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

    pub(in crate::cli::tui::fields::draft) fn advanced_changed(
        &self,
        base: &Config,
        field: AdvancedField,
    ) -> bool {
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

    pub(in crate::cli::tui::fields::draft) fn advanced_value(&self, field: AdvancedField) -> Value {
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
