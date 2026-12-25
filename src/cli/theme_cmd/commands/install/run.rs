use super::super::super::registry::{
    fetch_index, fetch_theme, find_entry, theme_path, write_meta, write_theme,
};
use crate::cli::output;
use crate::error::XFetchError;
use crate::runtime;

pub(crate) fn install(name: &str, force: bool, json: bool) -> Result<(), XFetchError> {
    let index = fetch_index()?;
    let entry = find_entry(&index, name)?.clone();
    let target = theme_path(&entry.name);
    if target.exists() && !force {
        return Err(XFetchError::Config(format!(
            "theme '{}' is already installed; use --force to reinstall",
            entry.name
        )));
    }
    let content = fetch_theme(&index, &entry)?;
    write_theme(&target, &content)?;
    write_meta(&entry).map_err(XFetchError::Config)?;

    if json {
        return output::print_json(&serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "status": "installed",
            "name": entry.name,
            "version": entry.version,
            "path": target.display().to_string(),
        }));
    }
    runtime::info(format!(
        "Installed theme '{}' v{} to {}",
        entry.name,
        entry.version,
        target.display()
    ));
    Ok(())
}
