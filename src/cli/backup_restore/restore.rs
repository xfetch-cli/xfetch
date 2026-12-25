use super::apply::apply_plan;
use super::paths::{absolute_restore_root, backup_original_root, backup_path, normalize_lexical};
use super::planning::build_plan;
use super::report::emit_report;
use crate::cli::backup_cmd::{
    expand_path, load_bundle, read_optional_passphrase, safety_backup, validate_restored_config,
};
use crate::error::XFetchError;

pub fn restore(
    config_path: Option<String>,
    from: Option<String>,
    dry_run: bool,
    root: Option<String>,
    allow_external_paths: bool,
    passphrase_file: Option<String>,
    json: bool,
) -> Result<(), XFetchError> {
    if allow_external_paths && root.is_some() {
        return Err(XFetchError::Usage(
            "--allow-external-paths cannot be combined with --root".to_string(),
        ));
    }

    let backup_path = backup_path(from)?;
    let passphrase = read_optional_passphrase(passphrase_file.as_deref())?;
    let bundle = load_bundle(&backup_path, passphrase.as_deref())?;

    let remap_root = match root.as_deref() {
        Some(value) => Some(absolute_restore_root(value)?),
        None => None,
    };
    let config_override = config_path.as_deref().map(expand_path);
    let default_config = crate::config::default_config_path();
    let original_root = backup_original_root(&bundle.config_path);
    let allowed_root = normalize_lexical(&crate::config::config_dir().join("xfetch"))
        .unwrap_or_else(|| crate::config::config_dir().join("xfetch"));

    let plan = build_plan(
        &bundle,
        config_override.as_deref(),
        &default_config,
        remap_root.as_deref(),
        &original_root,
        &allowed_root,
        allow_external_paths,
        &backup_path,
    )?;

    let safety = if dry_run {
        None
    } else {
        safety_backup(config_path.clone())?
    };

    let applied = apply_plan(&plan, dry_run)?;

    let validation = if dry_run {
        None
    } else {
        applied
            .main_target
            .as_ref()
            .map(|target| validate_restored_config(target))
    };

    emit_report(
        json,
        &backup_path,
        dry_run,
        root.as_deref(),
        &applied.restored,
        &bundle.missing,
        safety.as_deref(),
        validation.as_ref(),
    )
}
