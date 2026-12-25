use super::plan::{
    PlannedRestore, estimated_restore_bytes, plan_restore_target, restore_file_limit,
};
use crate::cli::backup_cmd::BackupBundle;
use crate::error::XFetchError;
use std::path::Path;

const MAX_RESTORE_PAYLOAD_BYTES: u64 = 512 * 1024 * 1024;

#[allow(clippy::too_many_arguments)]
pub(super) fn build_plan<'a>(
    bundle: &'a BackupBundle,
    config_override: Option<&Path>,
    default_config: &Path,
    remap_root: Option<&Path>,
    original_root: &Path,
    allowed_root: &Path,
    allow_external_paths: bool,
    backup_path: &Path,
) -> Result<Vec<PlannedRestore<'a>>, XFetchError> {
    let mut plan = Vec::with_capacity(bundle.files.len());
    let mut payload_bytes = 0u64;
    for file in &bundle.files {
        let (target, confinement) = plan_restore_target(
            file,
            config_override,
            default_config,
            remap_root,
            original_root,
            allowed_root,
            allow_external_paths,
        )?;
        let estimated = estimated_restore_bytes(file);
        let limit = restore_file_limit(&file.role);
        if estimated > limit {
            return Err(XFetchError::Config(format!(
                "refusing to restore '{}': {} bytes exceeds the {} byte limit for role '{}'",
                file.path, estimated, limit, file.role
            )));
        }
        payload_bytes = payload_bytes.saturating_add(estimated);
        if payload_bytes > MAX_RESTORE_PAYLOAD_BYTES {
            return Err(XFetchError::Config(format!(
                "refusing to restore '{}': the decoded backup payload exceeds the {} MiB limit",
                backup_path.display(),
                MAX_RESTORE_PAYLOAD_BYTES / (1024 * 1024)
            )));
        }
        plan.push(PlannedRestore {
            file,
            target,
            confinement,
        });
    }
    Ok(plan)
}
