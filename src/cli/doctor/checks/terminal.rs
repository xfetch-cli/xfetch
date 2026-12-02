use super::push;
use crate::cli::doctor::report::Status;
use crate::config::Config;
use crate::ui;
use std::io::IsTerminal;

pub(crate) fn check_terminal(checks: &mut Vec<crate::cli::doctor::Check>, config: &Config) {
    let is_tty = std::io::stdout().is_terminal();
    push(
        checks,
        "terminal",
        "stdout",
        if is_tty { Status::Ok } else { Status::Warn },
        if is_tty {
            "tty".to_string()
        } else {
            "not a tty (images and effects are disabled)".to_string()
        },
    );

    let width = match crossterm::terminal::size() {
        Ok((width, height)) if width > 0 && height > 0 => {
            push(
                checks,
                "terminal",
                "size",
                Status::Ok,
                format!("{width}x{height}"),
            );
            width as usize
        }
        _ => {
            push(
                checks,
                "terminal",
                "size",
                Status::Warn,
                "unavailable (falls back to 80x24 geometry)".to_string(),
            );
            80
        }
    };

    let protocol = image_protocol(config);
    push(checks, "terminal", "image protocol", Status::Ok, protocol);

    let diagnostics = ui::logo_diagnostics(config, width);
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

pub(crate) fn image_protocol(config: &Config) -> &'static str {
    if std::env::var_os("KITTY_WINDOW_ID").is_some() && config.logo_kitty.unwrap_or(true) {
        return "kitty graphics";
    }
    let term_program = std::env::var("TERM_PROGRAM").unwrap_or_default();
    let lc_terminal = std::env::var("LC_TERMINAL").unwrap_or_default();
    for value in [&term_program, &lc_terminal] {
        if value.contains("iTerm")
            || value.contains("WezTerm")
            || value.contains("mintty")
            || value.contains("rio")
            || value.contains("WarpTerminal")
        {
            return "iterm inline image";
        }
    }
    "half blocks"
}
