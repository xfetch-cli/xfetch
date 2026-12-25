use crate::config::{Config, ModuleConfig};
use crate::info::platform::LivePolicy;

/// Module keys shown by the live daemon: the user's `daemon_live_modules` or
/// the platform's default live set.
pub(crate) fn live_modules(config: &Config, policy: &LivePolicy) -> Vec<String> {
    match &config.daemon_live_modules {
        Some(list) => list.clone(),
        None => policy.modules.iter().map(|s| s.to_string()).collect(),
    }
}

/// A `Config` whose modules are restricted to the live set. Everything else
/// (logo, colors, layout, daemon sizing) is inherited from the user config.
pub(crate) fn live_config(config: &Config, modules: &[String]) -> Config {
    let mut live = config.clone();
    live.modules = modules
        .iter()
        .map(|k| ModuleConfig::Simple(k.clone()))
        .collect();
    live
}
