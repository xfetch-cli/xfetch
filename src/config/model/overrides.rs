use serde_json::Value;

use super::config::Config;
use super::module::ModuleConfig;

/// Runtime overrides applied on top of the file, the theme and any config
/// providers. CLI flags always win.
#[derive(Debug, Clone, Default)]
pub struct ConfigOverrides {
    pub theme: Option<String>,
    pub layout: Option<String>,
    pub modules: Option<Vec<ModuleConfig>>,
    pub no_color: bool,
    pub offline: bool,
    pub no_cache: bool,
}

impl ConfigOverrides {
    /// Applies the fields that must be visible before the theme is resolved.
    pub fn apply_before_theme(&self, value: &mut Value) {
        if let Some(theme) = &self.theme
            && let Some(object) = value.as_object_mut()
        {
            object.insert("theme".to_string(), Value::String(theme.clone()));
        }
    }

    /// Applies the remaining fields after the theme and config providers.
    pub fn apply(&self, config: &mut Config) {
        if let Some(layout) = &self.layout {
            config.layout = Some(layout.clone());
        }
        if let Some(modules) = &self.modules {
            config.modules = modules.clone();
        }
        if self.no_color {
            config.no_color = true;
        }
        if self.offline {
            config.disable_ip_fetching = Some(true);
        }
        if self.no_cache {
            config.disable_cache = Some(true);
        }
    }
}
