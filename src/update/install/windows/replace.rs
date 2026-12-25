use crate::update::platform::binary_name;
use std::fs;
use std::path::{Path, PathBuf};

/// Keeps one backup and replaces the running executable.
///
/// `self-replace` renames the running image aside and moves the new binary into
/// place. Windows permits renaming a running executable, but not deleting it.
pub(crate) fn replace_binary(target_dir: &Path, new_binary: &Path) -> Result<PathBuf, String> {
    let target = target_dir.join(binary_name());
    let backup = target_dir.join("xfetch.exe.bak");

    if target.exists() {
        fs::copy(&target, &backup)
            .map_err(|err| format!("Cannot back up '{}': {}", target.display(), err))?;
    }

    if is_current_executable(&target) {
        // The running image can be renamed but not deleted; let self-replace
        // perform the Windows-specific swap.
        self_replace::self_replace(new_binary).map_err(|err| {
            format!(
                "Cannot replace '{}': {}. Close other xfetch processes and try again",
                target.display(),
                err
            )
        })?;
        let _ = fs::remove_file(new_binary);
    } else {
        // `--bin-dir` can point at an installation that is not the running
        // process. In that case a normal rename is enough (and works when the
        // target file is not in use).
        fs::rename(new_binary, &target).map_err(|err| {
            format!(
                "Cannot replace '{}': {}. Close any xfetch process using it and try again",
                target.display(),
                err
            )
        })?;
    }

    Ok(target)
}

fn is_current_executable(path: &Path) -> bool {
    if !path.exists() {
        return false;
    }
    let Ok(current) = std::env::current_exe() else {
        return false;
    };
    let current = fs::canonicalize(&current).unwrap_or(current);
    let path = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    normalized(&current) == normalized(&path)
}

fn normalized(path: &Path) -> String {
    let mut text = path.to_string_lossy().replace('/', "\\");
    if let Some(rest) = text.strip_prefix("\\\\?\\") {
        text = rest.to_string();
    }
    text.make_ascii_lowercase();
    text
}
