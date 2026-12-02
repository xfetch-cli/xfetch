//! Atomic file replacement helpers for the installers.
//!
//! Installing a binary or a manifest must never leave a half-written file
//! behind: a killed process, a full disk or a permission error mid-write
//! would corrupt the previous installation. Every destination is therefore
//! written through a hidden temporary file in the same directory and moved
//! over the target with a single rename:
//!
//! - The temporary lives next to the destination, so the rename stays inside
//!   one filesystem and is atomic even when the config directory sits on a
//!   different mount than `/tmp`.
//! - On error the temporary is removed and the previous file stays intact.
//! - On Windows, renaming over an in-use binary fails cleanly instead of
//!   truncating it (which is what the old direct copy did).

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

/// Monotonic suffix so consecutive calls in one process cannot collide.
static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// Copies `source` over `dest` atomically, preserving its permission bits.
pub fn copy_atomic(source: &Path, dest: &Path) -> io::Result<()> {
    let temp = temp_path(dest);
    let result = (|| {
        fs::copy(source, &temp)?;
        // fs::copy does not flush; sync before renaming so a power loss never
        // exposes a partially written file at the final path.
        sync_temp(&temp)?;
        fs::rename(&temp, dest)
    })();

    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

/// Flushes the staged temporary to disk. On Windows `FlushFileBuffers`
/// requires a handle with write access, so the read-only handle used on Unix
/// (`fs::copy` can leave the temporary read-only) fails with `Access Denied`
/// and every install was aborted. Unix keeps its read-only handle.
fn sync_temp(path: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        fs::OpenOptions::new().write(true).open(path)?.sync_all()
    }
    #[cfg(not(windows))]
    {
        fs::File::open(path)?.sync_all()
    }
}

/// Writes `contents` to `dest` atomically.
pub fn write_atomic(dest: &Path, contents: &[u8]) -> io::Result<()> {
    let temp = temp_path(dest);
    let result = (|| {
        let mut file = fs::File::create(&temp)?;
        file.write_all(contents)?;
        file.sync_all()?;
        fs::rename(&temp, dest)
    })();

    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result
}

/// Builds the hidden temporary path used for `dest`.
fn temp_path(dest: &Path) -> PathBuf {
    let name = dest
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("xfetch");
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    dest.with_file_name(format!(
        ".{}.xfetch-tmp-{}-{}",
        name,
        std::process::id(),
        counter
    ))
}

#[cfg(test)]
mod tests;
