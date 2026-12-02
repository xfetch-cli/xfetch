pub(crate) use crate::config::Config;
use crate::config::ConfigOverrides;
use crate::error::XFetchError;
use std::io::IsTerminal;

mod checks;
pub mod platform;
mod report;

pub use report::{Check, DoctorReport, Fix, Status};

pub fn run(
    network: bool,
    fix: bool,
    bench: bool,
    image: bool,
    json: bool,
    config_path: Option<String>,
    overrides: &ConfigOverrides,
) -> Result<(), XFetchError> {
    let (mut report, config) = build_report(network, fix, config_path, overrides);
    if bench {
        let (_info, benchmark) = crate::info::Info::with_config(&config, true);
        report.benchmark = benchmark;
    }
    let failures = report
        .checks
        .iter()
        .filter(|check| check.status == Status::Fail)
        .count();

    if json {
        crate::cli::output::print_json(&report)?;
    } else {
        report::print_human(&report);
        if image && std::io::stdout().is_terminal() {
            println!();
            println!("[image]");
            if let Err(err) = crate::ui::preview_logo(&config) {
                crate::runtime::warn(format!("image preview failed: {err}"));
            }
        }
    }

    if failures > 0 {
        return Err(XFetchError::Exit(crate::error::EXIT_GENERIC));
    }
    Ok(())
}

fn build_report(
    network: bool,
    fix: bool,
    config_path: Option<String>,
    overrides: &ConfigOverrides,
) -> (DoctorReport, Config) {
    let mut checks = Vec::new();
    let mut fixes = Vec::new();
    checks::check_environment(&mut checks);
    let config = checks::check_configuration(&mut checks, &mut fixes, fix, config_path, overrides);
    checks::check_terminal(&mut checks, &config);
    checks::check_addons(&mut checks);
    checks::check_cache(&mut checks, &mut fixes, fix);
    if network {
        checks::check_network(&mut checks);
    }

    (
        DoctorReport {
            schema_version: crate::cli::output::JSON_SCHEMA_VERSION,
            version: env!("CARGO_PKG_VERSION"),
            platform: platform::collect(),
            checks,
            fixes,
            benchmark: Vec::new(),
        },
        config,
    )
}

#[cfg(test)]
pub(crate) use checks::image_protocol;

#[cfg(test)]
mod tests;
