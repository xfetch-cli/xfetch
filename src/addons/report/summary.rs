use crate::addons::model::AddonKind;
use crate::runtime;

use super::model::InstallReport;

/// Prints the final installed/not-installed list for `install --all`.
pub fn print_install_summary(kind: AddonKind, report: &InstallReport) {
    if runtime::quiet() {
        return;
    }

    println!();
    println!(
        "Installed {} ({}):",
        kind.plural_label(),
        report.installed.len()
    );
    if report.installed.is_empty() {
        println!("  none");
    } else {
        for name in &report.installed {
            println!("  {}", name);
        }
    }

    let already = report.already_installed().collect::<Vec<_>>();
    if !already.is_empty() {
        println!();
        println!("Already installed ({}):", already.len());
        for skipped in already {
            println!("  {}", skipped.name);
        }
    }

    let failures = report.failures().collect::<Vec<_>>();
    println!();
    println!("Not installed ({}):", failures.len());
    if failures.is_empty() {
        println!("  none");
    } else {
        for skipped in failures {
            let reason = skipped
                .reason
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            println!("  {}  ({})", skipped.name, reason);
        }
    }
}
