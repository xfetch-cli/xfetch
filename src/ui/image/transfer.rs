use super::kitty::write_inline;
use base64::Engine as _;
use image::DynamicImage;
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

/// Transport used to hand the raw RGBA pixels to Kitty.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum KittyTransfer {
    /// Pixels are base64-encoded inside the graphics escape (default).
    Inline,
    /// Pixels are written to a temp file and only its path is sent.
    File,
}

impl KittyTransfer {
    pub(crate) fn from_config(value: Option<&str>) -> Self {
        match value {
            Some("file") => Self::File,
            _ => Self::Inline,
        }
    }
}

/// Sends the image path instead of the pixels. Any failure while creating or
/// writing the temp file falls back to the inline transport so the logo still
/// renders; Kitty reads and deletes the file once the escape is received.
pub(super) fn write_file_transfer<W: Write>(
    out: &mut W,
    img: &DynamicImage,
    cols: u32,
    rows: u32,
) -> io::Result<()> {
    write_file_transfer_in(out, img, cols, rows, &std::env::temp_dir())
}

pub(crate) fn write_file_transfer_in<W: Write>(
    out: &mut W,
    img: &DynamicImage,
    cols: u32,
    rows: u32,
    dir: &Path,
) -> io::Result<()> {
    let rgba = img.to_rgba8();
    match write_temp_rgba_in(dir, rgba.as_raw()) {
        Ok(path) => {
            let result = out.write_all(&kitty_file_sequence(&path, img, cols, rows));
            if result.is_err() {
                let _ = fs::remove_file(&path);
            }
            result
        }
        Err(_) => write_inline(out, img, cols, rows),
    }
}

pub(crate) fn kitty_file_sequence(
    path: &Path,
    img: &DynamicImage,
    cols: u32,
    rows: u32,
) -> Vec<u8> {
    let encoded =
        base64::engine::general_purpose::STANDARD.encode(path.to_string_lossy().as_bytes());
    format!(
        "\x1b_Gf=32,a=T,t=t,s={},v={},c={},r={};{}\x1b\\",
        img.width(),
        img.height(),
        cols,
        rows,
        encoded
    )
    .into_bytes()
}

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
