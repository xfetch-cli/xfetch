use super::super::super::registry::{fetch_index, find_entry, read_meta};
use crate::cli::output;
use crate::config::resolve_theme_path;
use crate::error::XFetchError;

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
