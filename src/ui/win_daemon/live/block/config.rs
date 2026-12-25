use crate::config::{Config, ModuleConfig};

pub(in crate::ui::win_daemon) fn live_modules(config: &Config) -> Vec<String> {
    match &config.daemon_live_modules {
        Some(list) => list.clone(),
        None => crate::info::platform::windows::live::LIVE_MODULES
            .iter()
            .map(|module| module.to_string())
            .collect(),
    }
}

pub(in crate::ui::win_daemon) fn live_config(config: &Config, modules: &[String]) -> Config {
    let mut live = config.clone();
    live.modules = modules
        .iter()
        .map(|key| ModuleConfig::Simple(key.clone()))
        .collect();
    live
}
