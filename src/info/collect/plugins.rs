use crate::config::InfoPluginConfig;
use crate::plugins::run_info_plugin;
use std::collections::HashMap;
use std::thread;

pub(super) fn load_plugin_info(plugins: &[InfoPluginConfig]) -> HashMap<String, Vec<String>> {
    // Each plugin is an independent subprocess: run them all at once instead
    // of serially (the plugin API protocol is untouched).
    thread::scope(|s| {
        let handles: Vec<_> = plugins
            .iter()
            .map(|plugin_cfg| {
                s.spawn(move || {
                    let key = format!("plugin:{}", plugin_cfg.plugin);
                    match run_info_plugin(plugin_cfg) {
                        Ok(lines) => Some((key, lines)),
                        Err(err) => {
                            eprintln!("Plugin '{}' error: {}", plugin_cfg.plugin, err);
                            None
                        }
                    }
                })
            })
            .collect();
        handles.into_iter().filter_map(|h| h.join().ok()?).collect()
    })
}
