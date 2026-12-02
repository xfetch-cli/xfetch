use crate::cli::doctor::platform::PlatformInfo;
use crate::runtime;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Ok,
    Warn,
    Fail,
}

impl Status {
    pub(crate) fn label(self) -> &'static str {
        match self {
            Status::Ok => "ok",
            Status::Warn => "warn",
            Status::Fail => "fail",
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Check {
    pub category: String,
    pub name: String,
    pub status: Status,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Fix {
    pub action: String,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct DoctorReport {
    pub schema_version: u32,
    pub version: &'static str,
    pub platform: PlatformInfo,
    pub checks: Vec<Check>,
    pub fixes: Vec<Fix>,
    pub benchmark: Vec<String>,
}

pub(crate) fn print_human(report: &DoctorReport) {
    println!(
        "xfetch {} doctor — {} {} ({})",
        report.version, report.platform.os, report.platform.arch, report.platform.family
    );
    if !runtime::quiet() {
        for detail in &report.platform.details {
            println!("  {:<22} {}", detail.name, detail.value);
        }
    }

    let mut current = "";
    for check in &report.checks {
        if runtime::quiet() && check.status == Status::Ok {
            continue;
        }
        if check.category != current {
            current = &check.category;
            println!();
            println!("[{}]", check.category);
        }
        println!(
            "  {:<6} {:<24} {}",
            check.status.label(),
            check.name,
            check.detail
        );
    }

    if !report.fixes.is_empty() {
        println!();
        println!("[fixes]");
        for fix in &report.fixes {
            println!("  {:<24} {}", fix.action, fix.detail);
        }
    }

    if !report.benchmark.is_empty() {
        println!();
        println!("[benchmark]");
        for line in &report.benchmark {
            println!("  {line}");
        }
    }

    let failures = report
        .checks
        .iter()
        .filter(|check| check.status == Status::Fail)
        .count();
    let warnings = report
        .checks
        .iter()
        .filter(|check| check.status == Status::Warn)
        .count();
    println!();
    println!(
        "{} checks: {} failures, {} warnings",
        report.checks.len(),
        failures,
        warnings
    );
}
