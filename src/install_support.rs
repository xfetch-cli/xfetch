//! Shared safety helpers for remote plugin/effect/extension installs.
//!
//! User-controlled names feed into temporary clone paths and user-controlled
//! repositories feed into `git clone`. Both are validated here so the three
//! installers cannot diverge: names may not escape the temp directory and
//! repositories may not be parsed as git options.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

const GIT_CMD: &str = "git";

/// Validates a guest name before it is used in a filesystem path.
///
/// Only `[A-Za-z0-9._-]` is accepted; empty names, `.`/`..` and path
/// separators are rejected.
pub fn validate_guest_name(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("Guest name must not be empty".to_string());
    }
    if name == "." || name == ".." {
        return Err(format!("Invalid guest name '{}'", name));
    }
    if name.contains('/') || name.contains('\\') {
        return Err(format!(
            "Invalid guest name '{}': path separators are not allowed",
            name
        ));
    }
    if !name
        .bytes()
        .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
    {
        return Err(format!(
            "Invalid guest name '{}': only ASCII letters, digits, '.', '_' and '-' are allowed",
            name
        ));
    }
    Ok(())
}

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

/// Rejects repository values that `git clone` could parse as options.
pub fn validate_repo(repo: &str) -> Result<(), String> {
    if repo.is_empty() {
        return Err("Repository URL must not be empty".to_string());
    }
    if repo.starts_with('-') {
        return Err(format!(
            "Invalid repository '{}': values starting with '-' are not allowed",
            repo
        ));
    }
    if repo.contains('\0') {
        return Err("Invalid repository: NUL bytes are not allowed".to_string());
    }
    Ok(())
}

/// Validates a catalog reference before it is passed to `git fetch`.
pub fn validate_reference(reference: &str) -> Result<(), String> {
    if reference.is_empty() {
        return Err("Reference must not be empty".to_string());
    }
    if reference.starts_with('-') {
        return Err(format!(
            "Invalid reference '{}': values starting with '-' are not allowed",
            reference
        ));
    }
    if reference.contains("..") {
        return Err(format!(
            "Invalid reference '{}': '..' is not allowed",
            reference
        ));
    }
    if reference
        .chars()
        .any(|ch| ch.is_control() || ch.is_whitespace() || ch == '\\')
    {
        return Err(format!(
            "Invalid reference '{}': control characters, whitespace and backslashes are not allowed",
            reference
        ));
    }
    Ok(())
}

/// Runs `git clone --depth 1 -- <repo> <dest>` with the option terminator so a
/// repository value can never be interpreted as a git flag, then checks out
/// `reference` (branch, tag or commit) when one is supplied.
pub fn clone_repository(
    repo: &str,
    dest: &Path,
    label: &str,
    reference: Option<&str>,
) -> Result<(), String> {
    validate_repo(repo)?;
    if let Some(reference) = reference {
        validate_reference(reference)?;
    }

    let status = Command::new(GIT_CMD)
        .args(["clone", "--depth", "1", "--"])
        .arg(repo)
        .arg(dest)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|err| format!("Failed to run git: {}. Is git installed?", err))?;

    if !status.success() {
        return Err(format!("Failed to clone {} repository", label));
    }

    if let Some(reference) = reference {
        run_git(
            dest,
            &["fetch", "--depth", "1", "--", "origin", reference],
            label,
        )?;
        run_git(dest, &["checkout", "--detach", "FETCH_HEAD"], label)?;
    }

    Ok(())
}

fn run_git(dest: &Path, args: &[&str], label: &str) -> Result<(), String> {
    let status = Command::new(GIT_CMD)
        .args(["-c", "advice.detachedHead=false"])
        .arg("-C")
        .arg(dest)
        .args(args)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .status()
        .map_err(|err| format!("Failed to run git: {}. Is git installed?", err))?;

    if !status.success() {
        return Err(format!(
            "Failed to check out the requested reference in the {} repository",
            label
        ));
    }
    Ok(())
}

/// True for http(s) URLs, which install prebuilt wasm artifacts directly.
pub fn is_url(value: &str) -> bool {
    value.starts_with("http://") || value.starts_with("https://")
}

pub fn has_path_separator(name: &str) -> bool {
    name.contains('/') || name.contains('\\')
}

/// Derives a guest name from a prebuilt wasm file, stripping the conventional
/// `xfetch-<kind>-` prefix when present.
pub fn name_from_wasm_file(path: &Path, prefix: &str) -> Option<String> {
    let stem = path.file_stem()?.to_str()?;
    let name = stem.strip_prefix(prefix).unwrap_or(stem);
    (!name.is_empty()).then(|| name.to_string())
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

/// Installs a wasm source directory when it declares an artifact, URL or
/// build. Returns `false` for native crates so the caller can fall back to the
/// cargo flow.
pub fn install_wasm_source(
    dir: &Path,
    label: &str,
    name: &str,
    sha256: Option<&str>,
    dest_dir: &Path,
    prefix: &str,
) -> Result<bool, String> {
    use crate::wasm::install::{self, SourceAction};

    match install::plan(dir, label, name)? {
        SourceAction::Install(plan) => {
            install::install(plan, sha256, dest_dir, prefix, name, label)?;
        }
        SourceAction::Download { url, manifest } => {
            install::download_and_install(&url, manifest, sha256, dest_dir, prefix, name, label)?;
        }
        SourceAction::BuildThenInstall { command } => {
            install::run_build(dir, &command)?;
            match install::plan(dir, label, name)? {
                SourceAction::Install(plan) => {
                    install::install(plan, sha256, dest_dir, prefix, name, label)?;
                }
                _ => {
                    return Err(format!(
                        "Build command in '{}' did not produce a wasm artifact",
                        dir.display()
                    ));
                }
            }
        }
        SourceAction::NotWasm => return Ok(false),
    }
    Ok(true)
}

#[cfg(test)]
mod tests;
