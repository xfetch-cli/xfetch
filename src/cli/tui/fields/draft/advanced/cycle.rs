use super::super::helpers::{cycle_choice, cycle_tri_state};
use super::super::state::{ConfigDraft, Dirty};
use crate::cli::tui::fields::targets::AdvancedField;

impl ConfigDraft {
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
}
