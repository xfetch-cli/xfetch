use super::super::push;
use crate::cli::doctor::report::Status;
use crate::config::Config;
use crate::ui::LogoDiagnostics;

pub(super) fn check_logo(
    checks: &mut Vec<crate::cli::doctor::Check>,
    config: &Config,
    diagnostics: &LogoDiagnostics,
) {
    push(
        checks,
        "terminal",
        "logo",
        if diagnostics.path_exists {
            Status::Ok
        } else {
            Status::Warn
        },
        diagnostics
            .path
            .clone()
            .unwrap_or_else(|| "default".to_string()),
    );
    push(
        checks,
        "terminal",
        "logo kind",
        Status::Ok,
        if diagnostics.is_image {
            "image"
        } else {
            "ascii"
        },
    );
    if let Some(requested) = diagnostics.requested_width {
        push(
            checks,
            "terminal",
            "logo width requested",
            Status::Ok,
            requested.to_string(),
        );
    }
    if let Some(printed) = diagnostics.printed_width {
        push(
            checks,
            "terminal",
            "logo width printed",
            Status::Ok,
            printed.to_string(),
        );
    }
    if let Some(lines) = diagnostics.ascii_lines {
        push(
            checks,
            "terminal",
            "logo lines",
            Status::Ok,
            lines.to_string(),
        );
    }
    push(
        checks,
        "terminal",
        "logo gap",
        Status::Ok,
        diagnostics.gap.to_string(),
    );
    if let Some(content_width) = diagnostics.content_width {
        let label = if config.layout.as_deref() == Some("right") {
            "content width (right)"
        } else {
            "content width"
        };
        push(
            checks,
            "terminal",
            label,
            Status::Ok,
            content_width.to_string(),
        );
    }
    if let Some(image_x) = diagnostics.image_x {
        push(
            checks,
            "terminal",
            "image column",
            Status::Ok,
            image_x.to_string(),
        );
    }
}
