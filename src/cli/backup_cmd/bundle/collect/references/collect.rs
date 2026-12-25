use crate::cli::backup_cmd::{BackupFile, MissingFile};
use crate::config::Config;
use std::collections::HashSet;
use std::path::Path;

use super::super::theme::{collect_config_asset, collect_theme};
use super::collect_arg_paths;
use super::routes::{collect_routes, provider_routes};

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

        let routes = provider_routes(provider);

        if let Some(routes) = routes {
            collect_routes(
                config_path,
                &provider.extension,
                &routes,
                files,
                missing,
                warnings,
                seen,
                providers,
                depth,
            );
        }

        if let Some(args) = &provider.args {
            collect_arg_paths(args, config_path.parent(), files, missing, warnings, seen);
        }
    }
}
