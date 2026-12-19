mod advanced;
mod custom_x;
mod helpers;
mod logo;

use crate::config::Config;
use crate::ui::custom_x::CustomX;
use serde_json::Value;
use std::collections::HashSet;

use self::custom_x::{custom_x_field_value, custom_x_key};
use super::targets::{AdvancedField, CustomXField, LogoField};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Dirty {
    Advanced(AdvancedField),
    Logo(LogoField),
    CustomX(CustomXField),
}

#[derive(Clone)]
pub(crate) struct ConfigDraft {
    palette_style: Option<String>,
    key_width: Option<usize>,
    footer_text: Option<String>,
    os_wsl_style: Option<String>,
    header_icons: Option<Vec<String>>,
    daemon: bool,
    daemon_min_rows: Option<u32>,
    daemon_live: bool,
    daemon_live_refresh: Option<u64>,
    daemon_live_modules: Option<Vec<String>>,
    daemon_live_reload: bool,
    disable_ip_fetching: Option<bool>,
    disable_cache: Option<bool>,
    logo_path: Option<String>,
    ascii: Option<String>,
    logo_width: Option<u32>,
    logo_height: Option<u32>,
    logo_gap: Option<u32>,
    logo_padding: Option<usize>,
    logo_type: Option<String>,
    logo_kitty_transfer: Option<String>,
    logo_kitty: Option<bool>,
    logo_color: Option<String>,
    logo_colors: Option<Vec<String>>,
    custom_x: CustomX,
    dirty: HashSet<Dirty>,
}

impl ConfigDraft {
    pub(crate) fn new(config: &Config) -> Self {
        Self {
            palette_style: config.palette_style.clone(),
            key_width: config.key_width,
            footer_text: config.footer_text.clone(),
            os_wsl_style: config.os_wsl_style.clone(),
            header_icons: config.header_icons.clone(),
            daemon: config.daemon,
            daemon_min_rows: config.daemon_min_rows,
            daemon_live: config.daemon_live,
            daemon_live_refresh: config.daemon_live_refresh,
            daemon_live_modules: config.daemon_live_modules.clone(),
            daemon_live_reload: config.daemon_live_reload,
            disable_ip_fetching: config.disable_ip_fetching,
            disable_cache: config.disable_cache,
            logo_path: config.logo_path.clone(),
            ascii: config.ascii.clone(),
            logo_width: config.logo_width,
            logo_height: config.logo_height,
            logo_gap: config.logo_gap,
            logo_padding: config.logo_padding,
            logo_type: config.logo_type.clone(),
            logo_kitty_transfer: config.logo_kitty_transfer.clone(),
            logo_kitty: config.logo_kitty,
            logo_color: config.logo_color.clone(),
            logo_colors: config.logo_colors.clone(),
            custom_x: config.custom_x.clone().unwrap_or_default(),
            dirty: HashSet::new(),
        }
    }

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
