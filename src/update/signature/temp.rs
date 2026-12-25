use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub(super) fn temp_dir() -> Result<PathBuf, String> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("xfetch-cosign-{}-{}", std::process::id(), stamp));
    #[cfg(unix)]
    let created = {
        use std::os::unix::fs::DirBuilderExt;
        fs::DirBuilder::new().mode(0o700).create(&dir)
    };
    #[cfg(not(unix))]
    let created = fs::create_dir(&dir);
    created.map_err(|err| {
        format!(
            "Cannot create temporary directory '{}': {}",
            dir.display(),
            err
        )
    })?;
    Ok(dir)
}
