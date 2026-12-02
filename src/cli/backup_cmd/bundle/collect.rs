use super::super::store::resolve_relative;
use super::super::*;
use crate::addons::model::AddonKind;
use crate::config::{Config, resolve_theme_path};
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(super) fn collect_config_references(
    config: &Config,
    config_path: &Path,
    files: &mut Vec<BackupFile>,
    missing: &mut Vec<MissingFile>,
    warnings: &mut Vec<String>,
    seen: &mut HashSet<String>,
    providers: &mut Vec<String>,
    depth: usize,
) {
    if depth > 5 {
        warnings.push("config provider nesting is too deep; stopping".to_string());
        return;
    }

    collect_theme(config, files, missing, seen);
    collect_config_asset(config, files, missing, warnings, seen);

    for provider in &config.config_providers {
        if !providers.iter().any(|name| name == &provider.extension) {
            providers.push(provider.extension.clone());
        }

        let routes = provider
            .args
            .as_ref()
            .and_then(|args| args.get("routes"))
            .and_then(|value| value.as_str())
            .map(str::to_string)
            .or_else(|| {
                provider
                    .extension
                    .to_ascii_lowercase()
                    .contains("roulette")
                    .then(|| "~/.config/xfetch/routes.json".to_string())
            });

        if let Some(routes) = routes {
            let routes_path = resolve_relative(config_path.parent(), &routes);
            match fs::read_to_string(&routes_path) {
                Ok(content) => {
                    add_file_text(
                        files,
                        seen,
                        "routes",
                        &routes_path,
                        Some(&provider.extension),
                        &content,
                    );
                    match serde_json::from_str::<Vec<Route>>(&content) {
                        Ok(route_list) => {
                            let base = routes_path
                                .parent()
                                .unwrap_or_else(|| Path::new("."))
                                .to_path_buf();
                            for route in route_list {
                                let path = resolve_relative(Some(&base), &route.path);
                                match fs::read_to_string(&path) {
                                    Ok(content) => {
                                        let is_new = !seen.contains(&path.display().to_string());
                                        add_file_text(
                                            files,
                                            seen,
                                            "route-config",
                                            &path,
                                            route.name.as_deref(),
                                            &content,
                                        );
                                        if !is_new {
                                            continue;
                                        }
                                        match parse_jsonc_str_strict(&content) {
                                            Ok(value) => {
                                                match serde_json::from_value::<Config>(value) {
                                                    Ok(route_config) => {
                                                        collect_config_references(
                                                            &route_config,
                                                            &path,
                                                            files,
                                                            missing,
                                                            warnings,
                                                            seen,
                                                            providers,
                                                            depth + 1,
                                                        );
                                                    }
                                                    Err(err) => warnings.push(format!(
                                                        "route config '{}' schema could not be read: {err}",
                                                        path.display()
                                                    )),
                                                }
                                            }
                                            Err(err) => warnings.push(format!(
                                                "route config '{}' could not be parsed: {err}",
                                                path.display()
                                            )),
                                        }
                                    }
                                    Err(err) => missing.push(MissingFile {
                                        role: "route-config".to_string(),
                                        path: path.display().to_string(),
                                        reason: err.to_string(),
                                    }),
                                }
                            }
                        }
                        Err(err) => warnings.push(format!(
                            "routes file '{}' could not be parsed: {}",
                            routes_path.display(),
                            err
                        )),
                    }
                }
                Err(err) => missing.push(MissingFile {
                    role: "routes".to_string(),
                    path: routes_path.display().to_string(),
                    reason: err.to_string(),
                }),
            }
        }

        if let Some(args) = &provider.args {
            collect_arg_paths(args, config_path.parent(), files, missing, warnings, seen);
        }
    }
}

pub(super) fn collect_arg_paths(
    value: &serde_json::Value,
    base: Option<&Path>,
    files: &mut Vec<BackupFile>,
    missing: &mut Vec<MissingFile>,
    warnings: &mut Vec<String>,
    seen: &mut HashSet<String>,
) {
    match value {
        serde_json::Value::String(text) if looks_like_path(text) => {
            let path = resolve_relative(base, text);
            if path.is_file() {
                add_asset_file(files, missing, warnings, seen, "provider-file", &path, None);
            }
        }
        serde_json::Value::Array(items) => {
            for item in items {
                collect_arg_paths(item, base, files, missing, warnings, seen);
            }
        }
        serde_json::Value::Object(map) => {
            for (key, item) in map {
                if key == "routes" {
                    continue;
                }
                collect_arg_paths(item, base, files, missing, warnings, seen);
            }
        }
        _ => {}
    }
}

fn looks_like_path(value: &str) -> bool {
    if value.starts_with("http://") || value.starts_with("https://") {
        return false;
    }
    value.starts_with('~')
        || value.starts_with('/')
        || value.starts_with("./")
        || value.starts_with("../")
        || [
            ".json", ".jsonc", ".txt", ".png", ".jpg", ".jpeg", ".gif", ".bmp", ".ico", ".webp",
            ".tiff", ".svg",
        ]
        .iter()
        .any(|extension| value.ends_with(extension))
}

pub(super) fn collect_theme(
    config: &Config,
    files: &mut Vec<BackupFile>,
    missing: &mut Vec<MissingFile>,
    seen: &mut HashSet<String>,
) {
    let Some(theme) = &config.theme else {
        return;
    };
    if let Some(path) = resolve_theme_path(theme) {
        match fs::read_to_string(&path) {
            Ok(content) => add_file_text(files, seen, "theme", &path, Some(theme), &content),
            Err(err) => missing.push(MissingFile {
                role: "theme".to_string(),
                path: path.display().to_string(),
                reason: err.to_string(),
            }),
        }
    } else {
        missing.push(MissingFile {
            role: "theme".to_string(),
            path: theme.clone(),
            reason: "theme not found".to_string(),
        });
    }
}

pub(super) fn collect_config_asset(
    config: &Config,
    files: &mut Vec<BackupFile>,
    missing: &mut Vec<MissingFile>,
    warnings: &mut Vec<String>,
    seen: &mut HashSet<String>,
) {
    let (value, role) = if let Some(path) = &config.logo_path {
        (Some(path.as_str()), "logo")
    } else if let Some(path) = &config.ascii {
        (Some(path.as_str()), "ascii")
    } else {
        (None, "asset")
    };
    let Some(value) = value else {
        return;
    };
    let path = expand_path(value);
    if path.is_file() {
        add_asset_file(files, missing, warnings, seen, role, &path, None);
    } else {
        missing.push(MissingFile {
            role: role.to_string(),
            path: path.display().to_string(),
            reason: "file not found".to_string(),
        });
    }
}

pub(super) fn collect_addons(
    files: &mut Vec<BackupFile>,
    missing: &mut Vec<MissingFile>,
    warnings: &mut Vec<String>,
    seen: &mut HashSet<String>,
) {
    let mut total = 0u64;
    for kind in [
        AddonKind::Plugin,
        AddonKind::Effect,
        AddonKind::Extension,
        AddonKind::Command,
    ] {
        let installed = match kind {
            AddonKind::Plugin => crate::plugins::list_plugins(),
            AddonKind::Effect => crate::effects::list_effects(),
            AddonKind::Extension => crate::extensions::list_extensions(),
            AddonKind::Command => crate::commands::list_commands(),
        };
        let installed = match installed {
            Ok(installed) => installed,
            Err(err) => {
                warnings.push(format!("could not list {}: {}", kind.plural_label(), err));
                continue;
            }
        };

        for (name, path) in installed {
            let label = format!("{}:{}", kind.label(), name);
            if let Ok(metadata) = fs::metadata(&path) {
                if metadata.len() > MAX_ADDON_BYTES {
                    warnings.push(format!(
                        "skipping {} artifact ({} > {} bytes)",
                        label,
                        metadata.len(),
                        MAX_ADDON_BYTES
                    ));
                } else if total + metadata.len() > MAX_TOTAL_ADDON_BYTES {
                    warnings.push(format!(
                        "skipping {} artifact (addon backup size limit reached)",
                        label
                    ));
                } else if let Ok(bytes) = fs::read(&path) {
                    total += bytes.len() as u64;
                    add_file_bytes(files, seen, "addon-artifact", &path, Some(&label), &bytes);
                }
            }

            let manifest = kind.directory().join(kind.manifest_name(&name));
            if manifest.is_file()
                && let Ok(content) = fs::read_to_string(&manifest)
            {
                add_file_text(
                    files,
                    seen,
                    "addon-manifest",
                    &manifest,
                    Some(&label),
                    &content,
                );
            }
            let receipt = kind.receipt_path(&name);
            if receipt.is_file()
                && let Ok(content) = fs::read_to_string(&receipt)
            {
                add_file_text(
                    files,
                    seen,
                    "addon-receipt",
                    &receipt,
                    Some(&label),
                    &content,
                );
            } else {
                missing.push(MissingFile {
                    role: "addon-receipt".to_string(),
                    path: receipt.display().to_string(),
                    reason: "receipt not found".to_string(),
                });
            }
        }
    }
}

pub(super) fn add_asset_file(
    files: &mut Vec<BackupFile>,
    missing: &mut Vec<MissingFile>,
    warnings: &mut Vec<String>,
    seen: &mut HashSet<String>,
    role: &str,
    path: &Path,
    name: Option<&str>,
) {
    if seen.contains(&path.display().to_string()) {
        return;
    }
    let metadata = match fs::metadata(path) {
        Ok(metadata) => metadata,
        Err(err) => {
            missing.push(MissingFile {
                role: role.to_string(),
                path: path.display().to_string(),
                reason: err.to_string(),
            });
            return;
        }
    };
    if metadata.len() > MAX_ASSET_BYTES {
        warnings.push(format!(
            "skipping asset '{}' ({} > {} bytes)",
            path.display(),
            metadata.len(),
            MAX_ASSET_BYTES
        ));
        return;
    }
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) => {
            missing.push(MissingFile {
                role: role.to_string(),
                path: path.display().to_string(),
                reason: err.to_string(),
            });
            return;
        }
    };
    if is_text_asset(path)
        && let Ok(text) = String::from_utf8(bytes.clone())
    {
        add_file_text(files, seen, role, path, name, &text);
        return;
    }
    add_file_bytes(files, seen, role, path, name, &bytes);
}

pub(super) fn is_text_asset(path: &Path) -> bool {
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    !matches!(
        extension.as_str(),
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "ico" | "webp" | "tiff"
    )
}

pub(super) fn add_file_text(
    files: &mut Vec<BackupFile>,
    seen: &mut HashSet<String>,
    role: &str,
    path: &Path,
    name: Option<&str>,
    content: &str,
) {
    let key = path.display().to_string();
    if seen.insert(key.clone()) {
        files.push(BackupFile {
            role: role.to_string(),
            path: key,
            name: name.map(str::to_string),
            encoding: None,
            content: content.to_string(),
        });
    }
}

pub(super) fn add_file_bytes(
    files: &mut Vec<BackupFile>,
    seen: &mut HashSet<String>,
    role: &str,
    path: &Path,
    name: Option<&str>,
    bytes: &[u8],
) {
    let key = path.display().to_string();
    if seen.insert(key.clone()) {
        files.push(BackupFile {
            role: role.to_string(),
            path: key,
            name: name.map(str::to_string),
            encoding: Some("base64".to_string()),
            content: BASE64.encode(bytes),
        });
    }
}
