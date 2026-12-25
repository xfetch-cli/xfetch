use crate::addons::model::AddonEntry;

/// Prints one installed addon with its manifest, capabilities and the config
/// snippet required to enable it.
pub fn print_info(entry: &AddonEntry) {
    println!("Name: {}", entry.name);
    println!("Type: {} ({})", entry.kind.label(), entry.manifest_kind());
    println!("Runtime: {}", entry.runtime.as_str());
    if let Some(version) = entry.version() {
        println!("Version: {}", version);
    }
    if let Some(description) = entry.description() {
        println!("Description: {}", description);
    }
    println!("Path: {}", entry.path.display());
    if let Some(source) = &entry.manifest_source {
        println!("Manifest: {}", source);
    }
    if let Some(receipt) = &entry.receipt {
        println!("Install source: {} ({})", receipt.source, receipt.runtime);
        if let Some(repo) = &receipt.repo {
            println!("Repository: {}", repo);
        }
        if let Some(reference) = &receipt.reference {
            println!("Reference: {}", reference);
        }
    }
    println!("Enabled: {}", if entry.enabled { "yes" } else { "no" });

    println!("Capabilities:");
    for line in entry.capability_lines() {
        println!("  {}", line);
    }
    if let Some(limits) = entry.limits_line() {
        println!("Limits: {}", limits);
    }

    println!("Configuration:");
    for line in entry.config_snippet() {
        println!("  {}", line);
    }
}
