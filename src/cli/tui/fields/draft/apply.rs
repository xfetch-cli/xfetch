use super::state::{ConfigDraft, Dirty};
use crate::config::Config;

impl ConfigDraft {
    pub(crate) fn apply(&self, config: &mut Config) {
        for dirty in &self.dirty {
            match dirty {
                Dirty::Advanced(field) => self.apply_advanced(config, *field),
                Dirty::Logo(field) => self.apply_logo(config, *field),
                Dirty::CustomX(_) => {}
            }
        }
        if self
            .dirty
            .iter()
            .any(|dirty| matches!(dirty, Dirty::CustomX(_)))
        {
            config.custom_x = Some(self.custom_x.clone());
        }
    }
}
