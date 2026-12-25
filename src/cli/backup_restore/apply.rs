use super::decode::decode_restore_file;
use super::guard::prepare_restore_parent;
use super::plan::PlannedRestore;
use crate::error::XFetchError;
use std::fs;
use std::path::PathBuf;

pub(super) struct Applied {
    pub(super) restored: Vec<String>,
    pub(super) main_target: Option<PathBuf>,
}

pub(super) fn apply_plan(
    plan: &[PlannedRestore<'_>],
    dry_run: bool,
) -> Result<Applied, XFetchError> {
    let mut restored = Vec::new();
    let mut main_target = None;
    for item in plan {
        let target = &item.target;
        if item.file.role == "config" {
            main_target = Some(target.clone());
        }
        restored.push(target.display().to_string());
        if dry_run {
            continue;
        }

        if let Some(confinement) = &item.confinement {
            prepare_restore_parent(confinement, target)?;
        } else if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|err| {
                XFetchError::Config(format!("cannot create '{}': {}", parent.display(), err))
            })?;
        }

        let bytes = decode_restore_file(item.file)?;
        crate::atomic_fs::write_atomic(target, &bytes).map_err(|err| {
            XFetchError::Config(format!("cannot write '{}': {}", target.display(), err))
        })?;
    }
    Ok(Applied {
        restored,
        main_target,
    })
}
