use crate::cli::backup_cmd::store::resolve_relative;
use crate::cli::backup_cmd::{BackupFile, MissingFile, Route};
use crate::config::ConfigProviderConfig;
use std::collections::HashSet;
use std::fs;
use std::path::Path;

use super::super::files::add_file_text;
use super::route::collect_route;

pub(crate) fn provider_routes(provider: &ConfigProviderConfig) -> Option<String> {
    provider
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
        })
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn collect_routes(
    config_path: &Path,
    extension: &str,
    routes: &str,
    files: &mut Vec<BackupFile>,
    missing: &mut Vec<MissingFile>,
    warnings: &mut Vec<String>,
    seen: &mut HashSet<String>,
    providers: &mut Vec<String>,
    depth: usize,
) {
    let routes_path = resolve_relative(config_path.parent(), routes);
    match fs::read_to_string(&routes_path) {
        Ok(content) => {
            add_file_text(
                files,
                seen,
                "routes",
                &routes_path,
                Some(extension),
                &content,
            );
            match serde_json::from_str::<Vec<Route>>(&content) {
                Ok(route_list) => {
                    let base = routes_path
                        .parent()
                        .unwrap_or_else(|| Path::new("."))
                        .to_path_buf();
                    for route in route_list {
                        collect_route(
                            route, &base, files, missing, warnings, seen, providers, depth,
                        );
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
