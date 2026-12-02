use super::super::registry::{
    fetch_index, fetch_theme, find_entry, read_meta, theme_path, version_newer, write_meta,
    write_theme,
};
use crate::cli::output;
use crate::error::XFetchError;
use crate::runtime;
use crate::themes::list_themes;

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

pub(crate) fn update(
    name: Option<&str>,
    all: bool,
    check: bool,
    force: bool,
    json: bool,
) -> Result<(), XFetchError> {
    if all && name.is_some() {
        return Err(XFetchError::Usage(
            "use either a theme name or --all, not both".to_string(),
        ));
    }
    if !all && name.is_none() {
        return Err(XFetchError::Usage(
            "specify a theme name or use --all".to_string(),
        ));
    }

    let index = fetch_index()?;
    let targets: Vec<String> = if all {
        list_themes()
            .map_err(XFetchError::Config)?
            .into_iter()
            .map(|(name, _)| name)
            .filter(|name| index.themes.iter().any(|entry| &entry.name == name))
            .collect()
    } else {
        vec![name.expect("validated above").to_string()]
    };

    let mut results = Vec::new();
    let mut any_update = false;
    for target in targets {
        let entry = find_entry(&index, &target)?;
        let meta = read_meta(&entry.name);
        let installed = meta.as_ref().map(|meta| meta.version.clone());
        let update_available =
            force || installed.is_none() || version_newer(installed.as_deref(), &entry.version);
        any_update |= update_available;

        if check {
            results.push(serde_json::json!({
                "name": entry.name,
                "installed": installed,
                "available": entry.version,
                "update_available": update_available,
            }));
            continue;
        }

        if !update_available {
            results.push(serde_json::json!({
                "name": entry.name,
                "installed": installed,
                "available": entry.version,
                "update_available": false,
                "status": "up-to-date",
            }));
            continue;
        }

        let content = fetch_theme(&index, entry)?;
        write_theme(&theme_path(&entry.name), &content)?;
        write_meta(entry).map_err(XFetchError::Config)?;
        results.push(serde_json::json!({
            "name": entry.name,
            "installed": installed,
            "available": entry.version,
            "update_available": true,
            "status": "updated",
        }));
    }

    if json {
        output::print_json(&serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "check": check,
            "themes": results,
        }))?;
    } else if check {
        if results.is_empty() {
            runtime::info("No matching themes to check.");
        }
        for result in &results {
            let name = result["name"].as_str().unwrap_or("?");
            let installed = result["installed"].as_str().unwrap_or("not installed");
            let available = result["available"].as_str().unwrap_or("?");
            let flag = if result["update_available"].as_bool().unwrap_or(false) {
                "update available"
            } else {
                "up to date"
            };
            println!("{name}: {installed} -> {available} ({flag})");
        }
    } else {
        for result in &results {
            let name = result["name"].as_str().unwrap_or("?");
            let status = result["status"].as_str().unwrap_or("updated");
            runtime::info(format!("{name}: {status}"));
        }
    }

    if check && any_update {
        return Err(XFetchError::Exit(crate::error::EXIT_GENERIC));
    }
    Ok(())
}
