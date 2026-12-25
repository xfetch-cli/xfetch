use crate::cli::{build_info_cmd, paths_cmd};
use crate::runtime;
use serde_json::{Map, Value, json};

pub fn collect(config_path: Option<String>) -> Value {
    let mut environment = Map::new();
    for name in [
        "TERM",
        "TERM_PROGRAM",
        "KITTY_WINDOW_ID",
        "COLORTERM",
        "SHELL",
        "XDG_SESSION_TYPE",
        "XDG_CURRENT_DESKTOP",
        "WAYLAND_DISPLAY",
        "DISPLAY",
        "XDG_CONFIG_HOME",
        "XDG_CACHE_HOME",
        "XDG_STATE_HOME",
    ] {
        if let Ok(value) = std::env::var(name) {
            environment.insert(name.to_string(), Value::String(value));
        }
    }

    json!({
        "schema_version": crate::cli::output::JSON_SCHEMA_VERSION,
        "build": build_info_cmd::collect(),
        "platform": crate::cli::doctor::platform::collect(),
        "environment": environment,
        "settings": {
            "log_level": runtime::log_level().as_str(),
            "log_json": runtime::log_json(),
            "offline": runtime::offline(),
            "no_color": runtime::no_color(),
            "quiet": runtime::quiet(),
            "verbose": runtime::verbose(),
        },
        "paths": paths_cmd::collect(config_path),
    })
}
