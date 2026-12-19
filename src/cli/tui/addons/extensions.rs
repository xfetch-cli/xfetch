use super::values::*;
use super::*;

impl AddonState {
    pub(crate) fn extension_active(&self, name: &str) -> bool {
        self.providers
            .iter()
            .any(|provider| provider.extension == name)
    }

    pub(crate) fn toggle_extension(&mut self, name: &str) {
        if self.extension_active(name) {
            self.providers.retain(|provider| provider.extension != name);
        } else {
            self.providers.push(ConfigProviderConfig {
                extension: name.to_string(),
                ..ConfigProviderConfig::default()
            });
        }
    }

    pub(crate) fn extension_option(&self, index: usize, field: AddonField) -> String {
        let Some(item) = self.extensions.get(index) else {
            return String::new();
        };
        let config = self
            .providers
            .iter()
            .find(|provider| provider.extension == item.name);
        match (field, config) {
            (AddonField::Args, Some(config)) => json_option(&config.args),
            (AddonField::TimeoutSecs, Some(config)) => number_option(config.timeout_secs),
            _ => String::new(),
        }
    }

    pub(crate) fn set_extension_option(
        &mut self,
        index: usize,
        field: AddonField,
        value: &str,
    ) -> Result<(), String> {
        let Some(item) = self.extensions.get(index).cloned() else {
            return Err("extension no longer exists".to_string());
        };
        match field {
            AddonField::Args => {
                let parsed = parse_json_option(value)?;
                self.ensure_provider(&item.name).args = parsed;
            }
            AddonField::TimeoutSecs => {
                let parsed = parse_number_option(value)?;
                self.ensure_provider(&item.name).timeout_secs = parsed;
            }
            _ => return Err(format!("{} is not an extension option", field.label())),
        }
        Ok(())
    }

    fn ensure_provider(&mut self, name: &str) -> &mut ConfigProviderConfig {
        if let Some(index) = self
            .providers
            .iter()
            .position(|provider| provider.extension == name)
        {
            return &mut self.providers[index];
        }
        self.providers.push(ConfigProviderConfig {
            extension: name.to_string(),
            ..ConfigProviderConfig::default()
        });
        self.providers.last_mut().expect("just pushed")
    }
}
