use crate::cli::args::Cli;
use crate::cli::{Context, output};
use crate::config::load_config_with_overrides;
use crate::error::XFetchError;
use crate::runtime;
use crate::themes::{export_current_theme, remove_theme, set_active_theme};
use std::path::PathBuf;

pub(crate) fn set(name: &str, cli: &Cli, ctx: &Context) -> Result<(), XFetchError> {
    let config_path = ctx
        .config_path
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(crate::config::default_config_path);
    set_active_theme(&config_path, name).map_err(XFetchError::Config)?;
    if cli.json {
        return output::print_json(&serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "status": "set",
            "theme": name,
            "path": config_path.display().to_string(),
        }));
    }
    runtime::info(format!("Theme set to '{}'.", name));
    Ok(())
}

pub(crate) fn remove(name: &str, cli: &Cli) -> Result<(), XFetchError> {
    remove_theme(name).map_err(XFetchError::Config)?;
    if cli.json {
        return output::print_json(&serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "status": "removed",
            "theme": name,
        }));
    }
    runtime::info(format!("Theme '{}' removed.", name));
    Ok(())
}

pub(crate) fn export(name: &str, cli: &Cli, ctx: &Context) -> Result<(), XFetchError> {
    let config = load_config_with_overrides(ctx.config_path.clone(), &ctx.overrides);
    let path = export_current_theme(&config, name).map_err(XFetchError::Config)?;
    if cli.json {
        return output::print_json(&serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "status": "exported",
            "theme": name,
            "path": path.display().to_string(),
        }));
    }
    runtime::info(format!("Theme exported to {}", path.display()));
    runtime::info(format!("Set it with: xfetch theme set {}", name));
    Ok(())
}
