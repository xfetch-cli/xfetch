use super::super::targets::{AdvancedField, CustomXField, LogoField};
use super::custom_x::{custom_x_field_value, custom_x_key};
use super::state::{ConfigDraft, Dirty};
use crate::config::Config;
use serde_json::Value;

impl ConfigDraft {
    pub(crate) fn extras(&self, base: &Config) -> Vec<(&'static str, Value)> {
        let mut out = Vec::new();
        for field in AdvancedField::ALL {
            if !self.dirty.contains(&Dirty::Advanced(field)) || !self.advanced_changed(base, field)
            {
                continue;
            }
            out.push((field.key(), self.advanced_value(field)));
        }
        for field in LogoField::ALL {
            if !self.dirty.contains(&Dirty::Logo(field)) || !self.logo_changed(base, field) {
                continue;
            }
            out.push((field.key(), self.logo_value(field)));
        }
        let base_custom = base.custom_x.clone().unwrap_or_default();
        for field in CustomXField::ALL {
            if !self.dirty.contains(&Dirty::CustomX(field))
                || self.custom_x_value(field) == custom_x_field_value(&base_custom, field)
            {
                continue;
            }
            out.push((custom_x_key(field), self.custom_x_value(field)));
        }
        out
    }

    fn custom_x_value(&self, field: CustomXField) -> Value {
        custom_x_field_value(&self.custom_x, field)
    }
}
