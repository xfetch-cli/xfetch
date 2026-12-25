use super::super::push;
use crate::cli::doctor::report::Status;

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
