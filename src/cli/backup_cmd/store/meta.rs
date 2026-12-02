use super::codec::load_bundle;
use super::time::format_utc;
use crate::cli::backup_cmd::{BACKUP_PREFIX, BackupMeta, SAFETY_PREFIX};
use crate::error::XFetchError;
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

pub(crate) fn collect_meta(dir: &Path) -> Result<Vec<BackupMeta>, XFetchError> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => {
            return Err(XFetchError::Config(format!(
                "cannot read '{}': {}",
                dir.display(),
                err
            )));
        }
    };

    let mut metas = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or_default();
        if !(name.starts_with(BACKUP_PREFIX) || name.starts_with(SAFETY_PREFIX)) {
            continue;
        }
        if !name.ends_with(".json") && !name.ends_with(".json.gz") {
            continue;
        }
        let metadata = entry.metadata().ok();
        let size = metadata.as_ref().map(|meta| meta.len()).unwrap_or(0);
        let compressed = name.ends_with(".gz");
        match load_bundle(&path, None) {
            Ok(bundle) => metas.push(BackupMeta {
                path,
                created_unix: bundle.created_unix,
                created_unix_ms: if bundle.created_unix_ms == 0 {
                    bundle.created_unix * 1000
                } else {
                    bundle.created_unix_ms
                },
                created_utc: bundle.created_utc,
                files: bundle.files.len(),
                missing: bundle.missing.len(),
                size,
                compressed,
            }),
            Err(_) => {
                let created = metadata
                    .and_then(|meta| meta.modified().ok())
                    .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                    .map(|duration| duration.as_secs())
                    .unwrap_or(0);
                metas.push(BackupMeta {
                    path,
                    created_unix: created,
                    created_unix_ms: created * 1000,
                    created_utc: format_utc(created),
                    files: 0,
                    missing: 0,
                    size,
                    compressed,
                });
            }
        }
    }
    Ok(metas)
}

pub(crate) fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];
    let mut size = bytes as f64;
    let mut unit = 0usize;
    while size >= 1024.0 && unit + 1 < UNITS.len() {
        size /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{bytes} B")
    } else {
        format!("{size:.1} {}", UNITS[unit])
    }
}
