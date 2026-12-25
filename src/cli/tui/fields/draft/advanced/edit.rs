use super::super::helpers::{
    optional_string, parse_bool, parse_optional_list, parse_optional_number, parse_tri_state,
};
use super::super::state::{ConfigDraft, Dirty};
use crate::cli::tui::fields::targets::AdvancedField;

impl ConfigDraft {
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
}
