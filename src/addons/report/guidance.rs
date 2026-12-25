use crate::addons::model::{AddonEntry, AddonKind};
use crate::config::Config;
use crate::runtime;

/// Prints the config snippet and declared capabilities after a successful
/// install. The installer has already printed the artifact path.
pub fn print_install_guidance(kind: AddonKind, name: &str) {
    if runtime::quiet() {
        return;
    }
    let path = kind
        .installed_path(name)
        .unwrap_or_else(|| kind.directory().join(kind.wasm_name(name)));
    let entry = AddonEntry::load(kind, name, &path, &Config::default());

    println!();
    println!("To enable '{}':", name);
    for line in entry.config_snippet() {
        println!("{}", line);
    }
    if let Some(limits) = entry.limits_line() {
        println!();
        println!("Limits: {}", limits);
    }
    let capabilities = entry.capability_lines();
    if !capabilities.is_empty() {
        println!("Capabilities:");
        for line in capabilities {
            println!("  {}", line);
        }
    }
}
