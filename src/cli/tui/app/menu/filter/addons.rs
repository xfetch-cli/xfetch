//! Per-addon-family filter matching for plugin, effect, extension, command and
//! layer rows.

use super::super::super::App;

impl App {
    pub(super) fn plugin_indices(&self) -> Vec<usize> {
        self.addons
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
            .collect()
    }

    pub(super) fn effect_indices(&self) -> Vec<usize> {
        self.addons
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
            .collect()
    }

    pub(super) fn extension_indices(&self) -> Vec<usize> {
        self.addons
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
            .collect()
    }

    pub(super) fn command_indices(&self) -> Vec<usize> {
        self.addons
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
            .collect()
    }

    pub(super) fn layer_indices(&self) -> Vec<usize> {
        self.addons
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
            .collect()
    }
}
