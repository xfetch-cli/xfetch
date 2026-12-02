use super::super::registry::{fetch_index, find_entry, read_meta};
use crate::cli::args::Cli;
use crate::cli::output;
use crate::config::resolve_theme_path;
use crate::error::XFetchError;
use crate::themes::list_themes;

pub(crate) fn list(cli: &Cli) -> Result<(), XFetchError> {
    let themes = list_themes().map_err(XFetchError::Config)?;
    if cli.json {
        let entries: Vec<serde_json::Value> = themes
            .iter()
            .map(|(name, path)| {
                let meta = read_meta(name);
                serde_json::json!({
                    "name": name,
                    "path": path.display().to_string(),
                    "version": meta.as_ref().map(|meta| meta.version.clone()),
                    "source": meta.as_ref().map(|meta| meta.source.clone()),
                    "installed_unix": meta.as_ref().map(|meta| meta.installed_unix),
                })
            })
            .collect();
        return output::print_json(&serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "themes": entries,
        }));
    }
    if themes.is_empty() {
        println!("No themes installed.");
        println!(
            "Theme directory: {}",
            crate::config::default_themes_dir().display()
        );
    } else {
        println!("Available themes:");
        for (name, path) in &themes {
            let version = read_meta(name)
                .map(|meta| format!(" v{}", meta.version))
                .unwrap_or_default();
            println!("  {}{}  ({})", name, version, path.display());
        }
    }
    Ok(())
}

pub(crate) fn search(query: Option<&str>, json: bool) -> Result<(), XFetchError> {
    let index = fetch_index()?;
    let query = query.map(|query| query.to_ascii_lowercase());
    let entries: Vec<_> = index
        .themes
        .iter()
        .filter(|entry| {
            let Some(query) = &query else {
                return true;
            };
            entry.name.to_ascii_lowercase().contains(query)
                || entry.description.to_ascii_lowercase().contains(query)
                || entry
                    .tags
                    .iter()
                    .any(|tag| tag.to_ascii_lowercase().contains(query))
        })
        .collect();

    if json {
        return output::print_json(&serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "themes": entries,
        }));
    }

    println!(
        "{:<20} {:<10} {:<10} DESCRIPTION",
        "NAME", "VERSION", "AUTHOR"
    );
    for entry in entries {
        println!(
            "{:<20} {:<10} {:<10} {}",
            entry.name, entry.version, entry.author, entry.description
        );
    }
    Ok(())
}

pub(crate) fn info(name: &str, json: bool) -> Result<(), XFetchError> {
    let index = fetch_index()?;
    let entry = find_entry(&index, name)?;
    let meta = read_meta(&entry.name);
    if json {
        return output::print_json(&serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "theme": entry,
            "installed": resolve_theme_path(&entry.name).is_some(),
            "installed_version": meta.as_ref().map(|meta| meta.version.clone()),
        }));
    }
    println!("Name: {}", entry.name);
    println!("Author: {}", entry.author);
    println!("Version: {}", entry.version);
    println!("Description: {}", entry.description);
    if let Some(layout) = &entry.layout {
        println!("Layout: {}", layout);
    }
    if let Some(style) = &entry.palette_style {
        println!("Palette style: {}", style);
    }
    if !entry.tags.is_empty() {
        println!("Tags: {}", entry.tags.join(", "));
    }
    println!("Source: {}", entry.source);
    println!(
        "Installed: {}",
        if resolve_theme_path(&entry.name).is_some() {
            "yes"
        } else {
            "no"
        }
    );
    if let Some(meta) = meta {
        println!("Installed version: {}", meta.version);
    }
    Ok(())
}
