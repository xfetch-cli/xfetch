const COMMON: &[&str] = &[
    "config",
    "json",
    "color",
    "no_color",
    "quiet",
    "verbose",
    "log_level",
    "log_json",
];

const COMMON_NET: &[&str] = &[
    "config",
    "json",
    "color",
    "no_color",
    "offline",
    "quiet",
    "verbose",
    "log_level",
    "log_json",
];

const FETCH_OVERRIDES: &[&str] = &[
    "config",
    "json",
    "color",
    "no_color",
    "offline",
    "no_cache",
    "quiet",
    "verbose",
    "log_level",
    "log_json",
    "layout",
    "theme",
    "modules",
];

const UPDATE_OPTIONS: &[&str] = &[
    "json",
    "color",
    "no_color",
    "offline",
    "quiet",
    "verbose",
    "log_level",
    "log_json",
];

pub(super) fn globals_for(path: &str) -> &'static [&'static str] {
    let top = path.split(' ').next().unwrap_or_default();
    match top {
        "plugin" | "extension" | "command" | "layer" | "effects" | "addon" | "theme" | "logo"
        | "install" => COMMON_NET,
        "doctor" | "run" => FETCH_OVERRIDES,
        "config" => COMMON,
        "update" => UPDATE_OPTIONS,
        "modules" => &["json"],
        "paths" | "env" => &["config", "json"],
        "build-info" | "self-uninstall" => &["json"],
        "completions" | "man" | "schema" => &[],
        _ => COMMON,
    }
}
