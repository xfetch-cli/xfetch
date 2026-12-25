use crate::addons::model::AddonKind;

use super::query::search;

/// Prints search results as a readable list or JSON.
pub fn print_search(kind: AddonKind, query: Option<&str>, json: bool) -> Result<(), String> {
    let query = query.unwrap_or("");
    let entries = search(kind, query)?;

    if json {
        let body = serde_json::to_string_pretty(&entries)
            .map_err(|err| format!("Failed to serialize catalog results: {}", err))?;
        println!("{}", body);
        return Ok(());
    }

    if entries.is_empty() {
        if query.is_empty() {
            println!("No {} available in the catalog.", kind.plural_label());
        } else {
            println!("No {} matched '{}'.", kind.plural_label(), query);
        }
        return Ok(());
    }

    println!("Available {}:", kind.plural_label());
    for entry in entries {
        let version = entry.version.as_deref().unwrap_or("-");
        let entry_kind = entry.kind.as_deref().unwrap_or(kind.label());
        let runtime = entry.runtime.as_deref().unwrap_or("unknown");
        println!(
            "  {}  ({}, {}, v{})",
            entry.name, entry_kind, runtime, version
        );
        if !entry.description.is_empty() {
            println!("    {}", entry.description);
        }
        if let Some(category) = &entry.category {
            println!("    category: {}", category);
        }
        println!(
            "    install: {}",
            install_command(kind, entry.install_name())
        );
    }
    Ok(())
}

pub(super) fn install_command(kind: AddonKind, name: &str) -> String {
    match kind {
        AddonKind::Plugin => format!("xfetch plugin install {}", name),
        AddonKind::Effect => format!("xfetch effects install {}", name),
        AddonKind::Extension => format!("xfetch extension install {}", name),
        AddonKind::Command => format!("xfetch command install {}", name),
        AddonKind::Layer => format!("xfetch layer install {}", name),
    }
}
