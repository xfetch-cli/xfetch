use crate::addons::catalog;
use crate::addons::model::AddonKind;
use crate::addons::receipt::{InstallMethod, InstallReceipt};
use serde::Serialize;

use super::receipt_helpers::{
    installed_manifest_version, installed_names, is_newer, meets_min_core,
};

#[derive(Debug, Clone, Serialize)]
pub struct UpdateCheck {
    pub name: String,
    pub installed: Option<String>,
    pub available: Option<String>,
    pub update_available: bool,
    pub compatible: bool,
    pub min_xfetch_version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub method: Option<InstallMethod>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub planned_method: Option<&'static str>,
}

/// Machine-readable update check used by `--json`.
pub fn check(
    kind: AddonKind,
    name: Option<&str>,
    all: bool,
    source: bool,
    prebuilt: bool,
) -> Result<Vec<UpdateCheck>, String> {
    if source && prebuilt {
        return Err("Use either --source or --prebuilt, not both.".to_string());
    }
    if all && name.is_some() {
        return Err("Use either an addon name or --all, not both.".to_string());
    }
    if !all && name.is_none() {
        return Err(format!("Specify a {} name or use --all.", kind.label()));
    }

    let targets = if all {
        installed_names(kind)?
    } else {
        vec![name.expect("validated above").to_string()]
    };
    let entries = catalog::all(kind)?;
    let mut checks = Vec::new();

    for target in targets {
        let entry = entries
            .iter()
            .find(|entry| entry.name == target || entry.install_name() == target)
            .cloned();
        let receipt = InstallReceipt::load(kind, &target);
        let installed = receipt
            .as_ref()
            .and_then(|receipt| receipt.version.clone())
            .or_else(|| installed_manifest_version(kind, &target));
        let available = entry.as_ref().and_then(|entry| entry.version.clone());
        let compatible = entry.as_ref().map(meets_min_core).unwrap_or(true);
        let update_available = compatible && is_newer(installed.as_deref(), available.as_deref());
        let method = receipt.as_ref().and_then(|receipt| receipt.method);
        let planned_method = update_available.then(|| {
            if source {
                "source"
            } else if prebuilt {
                "prebuilt"
            } else if let Some(method) = method {
                method.as_str()
            } else {
                match receipt.as_ref().map(|receipt| receipt.source.as_str()) {
                    Some("url") => "prebuilt",
                    Some("local") => "source",
                    _ if entry.is_some() => "auto",
                    _ => "source",
                }
            }
        });
        checks.push(UpdateCheck {
            name: target,
            installed,
            available,
            update_available,
            compatible,
            min_xfetch_version: entry.and_then(|entry| entry.min_xfetch_version),
            method,
            planned_method,
        });
    }

    Ok(checks)
}
