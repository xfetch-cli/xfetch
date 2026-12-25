use crate::config::Config;
use crate::info::Info;
use crate::runtime;
use crate::ui::nodes::{format_palette, get_module_value};
use console::strip_ansi_codes;
use std::collections::BTreeMap;

pub fn value_for_key(info: &Info, config: &Config, key: &str) -> Option<String> {
    let value: Option<String> = if key == "palette" {
        Some(format_palette(config))
    } else if key == "name" {
        Some("xfetch".to_string())
    } else if key == "version" {
        Some(env!("CARGO_PKG_VERSION").to_string())
    } else if key == "header" {
        Some(format!("{}@{}", info.user, info.host_name))
    } else if key == "sep" {
        Some("---".to_string())
    } else if let Some(lines) = info.plugin_info.get(key) {
        Some(lines.join("\n"))
    } else {
        get_module_value(info, key)
    };

    value.map(|text: String| {
        if runtime::no_color() {
            strip_ansi_codes(&text).to_string()
        } else {
            text
        }
    })
}

pub fn collect_values(
    info: &Info,
    config: &Config,
    keys: &[String],
) -> BTreeMap<String, Option<String>> {
    keys.iter()
        .map(|key| (key.clone(), value_for_key(info, config, key)))
        .collect()
}
