use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use super::validate::validate_guest_name;

/// Creates the work directory with owner-only permissions on Unix.
#[cfg(unix)]
fn create_work_dir(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::DirBuilderExt;

    fs::DirBuilder::new().mode(0o700).create(path)
}

/// Creates the work directory with the platform default ACL on Windows.
#[cfg(not(unix))]
fn create_work_dir(path: &Path) -> std::io::Result<()> {
    fs::create_dir(path)
}

/// Creates a fresh, uniquely named working directory under the system temp
/// directory and returns its path.
///
/// The directory is created atomically with `create_dir`/`DirBuilder`, so an
/// existing file or symlink at the chosen path is never followed or removed.
/// On Unix the mode is `0700`, so cloned sources are not world-readable.
pub fn temp_work_dir(prefix: &str, name: &str) -> Result<PathBuf, String> {
    validate_guest_name(name)?;

    let base = std::env::temp_dir();
    let pid = std::process::id();
    for attempt in 0..32u32 {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        let dir = base.join(format!("{}{}-{}-{}-{}", prefix, name, pid, nanos, attempt));
        match create_work_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(err) => {
                return Err(format!(
                    "Failed to create temporary directory '{}': {}",
                    dir.display(),
                    err
                ));
            }
        }
    }

    Err("Failed to create a unique temporary install directory".to_string())
}

/// Searches the current checkout and its parent for a source directory named
/// `path`, optionally nested under `<subdir>/` or `<subdir>/<subdir>/`.
pub fn find_local_source_dir(path: &str, subdir: &str) -> Option<PathBuf> {
    let candidate = PathBuf::from(path);
    if candidate.is_dir() {
        return Some(candidate);
    }
    let cwd = std::env::current_dir().ok()?;
    let mut search = vec![
        cwd.join(path),
        cwd.join(subdir).join(path),
        cwd.join(subdir).join(subdir).join(path),
    ];
    if let Some(parent) = cwd.parent() {
        search.push(parent.join(subdir).join(path));
        search.push(parent.join(subdir).join(subdir).join(path));
    }
    search.into_iter().find(|candidate| candidate.is_dir())
}

/// Finds a cloned source directory at the repository root or one/two levels
/// down, matching the layouts used by the official repositories.
pub fn find_remote_source_dir(root: &Path, name: &str, subdir: &str) -> Option<PathBuf> {
    [
        root.join(name),
        root.join(subdir).join(name),
        root.join(subdir).join(subdir).join(name),
    ]
    .into_iter()
    .find(|candidate| candidate.is_dir())
}
