use crate::cli::backup_cmd::store::resolve_relative;
use crate::cli::backup_cmd::{BackupFile, MissingFile, Route};
use crate::config::{Config, parse_jsonc_str_strict};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

use super::super::files::add_file_text;
use super::collect::collect_config_references;

#[allow(clippy::too_many_arguments)]
pub(crate) fn collect_route(
    route: Route,
    base: &Path,
    files: &mut Vec<BackupFile>,
    missing: &mut Vec<MissingFile>,
    warnings: &mut Vec<String>,
    seen: &mut HashSet<String>,
    providers: &mut Vec<String>,
    depth: usize,
) {
    let path = resolve_relative(Some(base), &route.path);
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
                return;
            }
            match parse_jsonc_str_strict(&content) {
                Ok(value) => match serde_json::from_value::<Config>(value) {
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
                },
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
