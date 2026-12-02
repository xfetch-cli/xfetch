use super::super::super::*;
use super::files::{add_asset_file, add_file_text};
use super::theme::{collect_config_asset, collect_theme};
use crate::cli::backup_cmd::store::resolve_relative;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

#[allow(clippy::too_many_arguments)]
pub(crate) fn collect_config_references(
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

pub(crate) fn collect_arg_paths(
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
