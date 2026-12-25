use super::super::helpers::{list_text, number_option, on_off, tri_state};
use super::super::state::ConfigDraft;
use crate::cli::tui::fields::targets::AdvancedField;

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
}
