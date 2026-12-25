use std::collections::HashMap;

use super::config::Config;
use super::module::ModuleConfig;

impl Default for Config {
    fn default() -> Self {
        let mut icons = HashMap::new();
        icons.insert("os".to_string(), "\u{f17c}".to_string());
        icons.insert("kernel".to_string(), "\u{f17c}".to_string());
        icons.insert("hostname".to_string(), "\u{f109}".to_string());
        icons.insert("wm".to_string(), "\u{f08e}".to_string());
        icons.insert("packages".to_string(), "\u{f187}".to_string());
        icons.insert("shell".to_string(), "\u{f0e7}".to_string());
        icons.insert("cpu".to_string(), "\u{f2db}".to_string());
        icons.insert("gpu".to_string(), "\u{f0b9}".to_string());
        icons.insert("memory".to_string(), "\u{e266}".to_string());
        icons.insert("disk".to_string(), "\u{f0a0}".to_string());
        icons.insert("battery".to_string(), "\u{f240}".to_string());
        icons.insert("uptime".to_string(), "\u{f253}".to_string());
        icons.insert("terminal".to_string(), "\u{f0e7}".to_string());
        icons.insert("palette".to_string(), "\u{f0eb}".to_string());

        let mut colors = HashMap::new();
        colors.insert("os".to_string(), "Cyan".to_string());
        colors.insert("kernel".to_string(), "White".to_string());
        colors.insert("wm".to_string(), "Blue".to_string());

        Self {
            theme: None,
            ascii: None,
            logo_path: None,
            modules: vec![
                ModuleConfig::Simple("os".to_string()),
                ModuleConfig::Simple("kernel".to_string()),
                ModuleConfig::Simple("uptime".to_string()),
                ModuleConfig::Simple("packages".to_string()),
                ModuleConfig::Simple("wm".to_string()),
                ModuleConfig::Simple("shell".to_string()),
                ModuleConfig::Simple("disk".to_string()),
                ModuleConfig::Simple("cpu".to_string()),
                ModuleConfig::Simple("gpu".to_string()),
                ModuleConfig::Simple("memory".to_string()),
                ModuleConfig::Simple("battery".to_string()),
            ],
            show_colors: true,
            no_color: false,
            icons,
            colors,
            labels: HashMap::new(),
            formats: HashMap::new(),
            layout: None,
            header_icons: None,
            footer_text: None,
            palette_style: None,
            logo_animation: None,
            effects: None,
            info_plugins: Vec::new(),
            config_providers: Vec::new(),
            layers: Vec::new(),
            disable_ip_fetching: None,
            disable_cache: None,
            share_hide: Vec::new(),
            os_wsl_style: None,
            logo_width: None,
            logo_height: None,
            logo_gap: None,
            logo_kitty: None,
            logo_kitty_transfer: None,
            logo_color: None,
            logo_colors: None,
            logo_padding: None,
            logo_type: None,
            show_keys: false,
            key_width: None,
            daemon: false,
            daemon_min_rows: None,
            daemon_live: false,
            daemon_live_refresh: None,
            daemon_live_modules: None,
            daemon_live_reload: false,
            custom_x: None,
        }
    }
}
