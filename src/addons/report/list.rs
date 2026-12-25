use crate::addons::model::{AddonEntry, AddonKind};

/// Prints the installed addon list. The default layout is unchanged for
/// scripts; `verbose` adds kind, runtime, version, capabilities and state.
pub fn print_list(kind: AddonKind, entries: &[AddonEntry], verbose: bool) {
    if entries.is_empty() {
        println!("No {} installed.", kind.plural_label());
        println!("{} directory: {}", title(kind), kind.directory().display());
        return;
    }

    if !verbose {
        println!("Installed {}:", kind.plural_label());
        for entry in entries {
            println!("  {}  ({})", entry.name, entry.path.display());
        }
        return;
    }

    println!("Installed {}:", kind.plural_label());
    for entry in entries {
        let version = entry.version().unwrap_or("-");
        let state = if entry.enabled {
            "enabled"
        } else {
            "not enabled"
        };
        println!(
            "  {}  ({}, {}, v{}, {})",
            entry.name,
            entry.manifest_kind(),
            entry.runtime.as_str(),
            version,
            state
        );
        println!("    path: {}", entry.path.display());
        if let Some(description) = entry.description() {
            println!("    description: {}", description);
        }
        for line in entry.capability_lines() {
            println!("    {}", line);
        }
        if let Some(limits) = entry.limits_line() {
            println!("    limits: {}", limits);
        }
    }
}

fn title(kind: AddonKind) -> &'static str {
    match kind {
        AddonKind::Plugin => "Plugin",
        AddonKind::Effect => "Effect",
        AddonKind::Extension => "Extension",
        AddonKind::Command => "Command",
        AddonKind::Layer => "Layer",
    }
}
