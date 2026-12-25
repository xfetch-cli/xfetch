use super::super::push;
use crate::cli::doctor::report::Status;

pub(crate) fn check_config_values(
    checks: &mut Vec<crate::cli::doctor::Check>,
    config: &crate::config::Config,
) {
    if let Some(theme) = &config.theme {
        let status = if crate::config::resolve_theme_path(theme).is_some() {
            Status::Ok
        } else {
            Status::Warn
        };
        push(checks, "config", "theme", status, theme.clone());
    } else {
        push(checks, "config", "theme", Status::Ok, "default".to_string());
    }

    match config.layout.as_deref() {
        Some(layout) if crate::ui::is_known_layout(layout) => {
            push(checks, "config", "layout", Status::Ok, layout.to_string())
        }
        Some(layout) => push(
            checks,
            "config",
            "layout",
            Status::Warn,
            format!("{layout} (not in --list-layouts; the default is used)"),
        ),
        None => push(
            checks,
            "config",
            "layout",
            Status::Ok,
            "default".to_string(),
        ),
    }

    push(
        checks,
        "config",
        "modules",
        Status::Ok,
        config.modules.len().to_string(),
    );
    push(
        checks,
        "config",
        "cache",
        Status::Ok,
        if config.disable_cache.unwrap_or(false) {
            "disabled".to_string()
        } else {
            "enabled".to_string()
        },
    );
    push(
        checks,
        "config",
        "network probes",
        Status::Ok,
        if config.disable_ip_fetching.unwrap_or(false) {
            "disabled".to_string()
        } else {
            "enabled".to_string()
        },
    );
}
