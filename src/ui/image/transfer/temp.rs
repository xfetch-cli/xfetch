use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Once;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, SystemTime};

const TEMP_PREFIX: &str = "xfetch-tty-graphics-protocol-";
const TEMP_SUFFIX: &str = ".rgba";
const STALE_TEMP_AGE: Duration = Duration::from_secs(60 * 60);
static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);
static TEMP_PRUNE: Once = Once::new();

pub(crate) fn write_temp_rgba_in(dir: &Path, raw: &[u8]) -> io::Result<PathBuf> {
    prune_stale_temp_files(dir);
    let mut attempt = 0;
    loop {
        let path = dir.join(temp_file_name());
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        match options.open(&path) {
            Ok(mut file) => {
                let written = file.write_all(raw).and_then(|()| file.flush());
                if let Err(err) = written {
                    drop(file);
                    let _ = fs::remove_file(&path);
                    return Err(err);
                }
                return Ok(path);
            }
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists && attempt < 16 => {
                attempt += 1;
            }
            Err(err) => return Err(err),
        }
    }
}

pub(crate) fn temp_file_name() -> String {
    let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
    let nanos = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    format!(
        "{TEMP_PREFIX}{}-{counter}-{nanos}{TEMP_SUFFIX}",
        std::process::id()
    )
}

/// Removes stale files left by a terminal that did not delete them. Only runs
/// once per process, and only touches this prefix in the temp directory.
fn prune_stale_temp_files(dir: &Path) {
    TEMP_PRUNE.call_once(|| {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        let now = SystemTime::now();
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(name) = name.to_str() else {
                continue;
            };
            if !name.starts_with(TEMP_PREFIX) || !name.ends_with(TEMP_SUFFIX) {
                continue;
            }
            let Ok(modified) = entry.metadata().and_then(|meta| meta.modified()) else {
                continue;
            };
            if now
                .duration_since(modified)
                .is_ok_and(|age| age > STALE_TEMP_AGE)
            {
                let _ = fs::remove_file(entry.path());
            }
        }
    });
}
