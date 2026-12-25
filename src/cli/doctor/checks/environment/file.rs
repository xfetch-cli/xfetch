use super::super::push;
use crate::cli::doctor::report::Status;
use std::path::Path;

pub(crate) fn check_config_file(
    checks: &mut Vec<crate::cli::doctor::Check>,
    fixes: &mut Vec<crate::cli::doctor::Fix>,
    fix: bool,
    path: &Path,
) {
    if path.exists() {
        match crate::config::parse_jsonc_file_strict(path) {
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
            match crate::config::write_default_config(path) {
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
}
