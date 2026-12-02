use super::push;
use crate::cli::doctor::report::Status;
use crate::config::ConfigOverrides;

pub(crate) fn check_environment(checks: &mut Vec<crate::cli::doctor::Check>) {
    let profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };
    push(
        checks,
        "environment",
        "version",
        Status::Ok,
        format!("xfetch {} ({profile})", env!("CARGO_PKG_VERSION")),
    );

    match std::env::current_exe() {
        Ok(path) => push(
            checks,
            "environment",
            "binary",
            if path.is_file() {
                Status::Ok
            } else {
                Status::Fail
            },
            path.display().to_string(),
        ),
        Err(err) => push(
            checks,
            "environment",
            "binary",
            Status::Warn,
            format!("cannot resolve the running binary: {err}"),
        ),
    }

    for (name, status) in [
        ("TERM", Status::Ok),
        ("TERM_PROGRAM", Status::Ok),
        ("KITTY_WINDOW_ID", Status::Ok),
        ("COLORTERM", Status::Ok),
        ("XDG_SESSION_TYPE", Status::Ok),
        ("XDG_CURRENT_DESKTOP", Status::Ok),
        ("SHELL", Status::Ok),
    ] {
        if let Ok(value) = std::env::var(name) {
            push(checks, "environment", name, status, value);
        }
    }
}

pub(crate) fn check_configuration(
    checks: &mut Vec<crate::cli::doctor::Check>,
    fixes: &mut Vec<crate::cli::doctor::Fix>,
    fix: bool,
    config_path: Option<String>,
    overrides: &ConfigOverrides,
) -> crate::config::Config {
    let path = config_path
        .as_ref()
        .map(std::path::PathBuf::from)
        .unwrap_or_else(crate::config::default_config_path);

    if path.exists() {
        match crate::config::parse_jsonc_file_strict(&path) {
            Ok(value) => match serde_json::from_value::<crate::config::Config>(value) {
                Ok(_) => push(
                    checks,
                    "config",
                    "file",
                    Status::Ok,
                    path.display().to_string(),
                ),
                Err(err) => push(
                    checks,
                    "config",
                    "schema",
                    Status::Fail,
                    format!("invalid config schema: {err}"),
                ),
            },
            Err(err) => push(checks, "config", "file", Status::Fail, err),
        }
    } else {
        if fix {
            match crate::config::write_default_config(&path) {
                Ok(()) => {
                    fixes.push(crate::cli::doctor::Fix {
                        action: "generate-config".to_string(),
                        detail: path.display().to_string(),
                    });
                    push(
                        checks,
                        "config",
                        "file",
                        Status::Ok,
                        format!("{} (generated)", path.display()),
                    );
                }
                Err(err) => push(
                    checks,
                    "config",
                    "file",
                    Status::Fail,
                    format!("cannot generate '{}': {}", path.display(), err),
                ),
            }
        } else {
            push(
                checks,
                "config",
                "file",
                Status::Warn,
                format!("{} (not found; defaults are used)", path.display()),
            );
        }
    }

    let config = crate::config::load_config_with_overrides(config_path, overrides);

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

    config
}
