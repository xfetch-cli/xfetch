use super::super::targets::{AdvancedField, CustomXField, LogoField};
use crate::config::Config;
use crate::ui::custom_x::CustomX;
use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum Dirty {
    Advanced(AdvancedField),
    Logo(LogoField),
    CustomX(CustomXField),
}

#[derive(Clone)]
pub(crate) struct ConfigDraft {
    pub(super) palette_style: Option<String>,
    pub(super) key_width: Option<usize>,
    pub(super) footer_text: Option<String>,
    pub(super) os_wsl_style: Option<String>,
    pub(super) header_icons: Option<Vec<String>>,
    pub(super) daemon: bool,
    pub(super) daemon_min_rows: Option<u32>,
    pub(super) daemon_live: bool,
    pub(super) daemon_live_refresh: Option<u64>,
    pub(super) daemon_live_modules: Option<Vec<String>>,
    pub(super) daemon_live_reload: bool,
    pub(super) disable_ip_fetching: Option<bool>,
    pub(super) disable_cache: Option<bool>,
    pub(super) logo_path: Option<String>,
    pub(super) ascii: Option<String>,
    pub(super) logo_width: Option<u32>,
    pub(super) logo_height: Option<u32>,
    pub(super) logo_gap: Option<u32>,
    pub(super) logo_padding: Option<usize>,
    pub(super) logo_type: Option<String>,
    pub(super) logo_kitty_transfer: Option<String>,
    pub(super) logo_kitty: Option<bool>,
    pub(super) logo_color: Option<String>,
    pub(super) logo_colors: Option<Vec<String>>,
    pub(super) custom_x: CustomX,
    pub(super) dirty: HashSet<Dirty>,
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
}
