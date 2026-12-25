use crate::cli::args::Cli;
use crate::cli::output;
use crate::error::XFetchError;
use crate::runtime;

pub(super) fn handle(cli: &Cli, json: bool) -> Option<Result<(), XFetchError>> {
    if cli.daemon_stop {
        let stopped = crate::ui::stop_daemon();
        if json {
            return Some(output::print_json(&serde_json::json!({"stopped": stopped})));
        }
        runtime::info(if stopped {
            "Daemon stopped."
        } else {
            "No daemon running."
        });
        return Some(Ok(()));
    }

    if cli.daemon_live_stop {
        let stopped = crate::ui::stop_live_daemon();
        if json {
            return Some(output::print_json(&serde_json::json!({"stopped": stopped})));
        }
        runtime::info(if stopped {
            "Live daemon stopped."
        } else {
            "No live daemon running."
        });
        return Some(Ok(()));
    }

    if cli.gen_config {
        return Some(gen_config(cli, json));
    }

    None
}

fn gen_config(cli: &Cli, json: bool) -> Result<(), XFetchError> {
    let path = crate::config::generate_config(
        cli.config.clone(),
        cli.logo.as_deref(),
        cli.layout.as_deref(),
    )
    .map_err(|err| XFetchError::GenConfig(err.to_string()))?;
    if json {
        return output::print_json(&serde_json::json!({
            "path": path.display().to_string(),
        }));
    }
    runtime::info(format!("Generated config: {}", path.display()));
    runtime::info("Run xfetch to see the new layout.");
    Ok(())
}
