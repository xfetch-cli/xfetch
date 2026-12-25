use std::path::{Path, PathBuf};

pub(super) fn extract_binary(bytes: &[u8], dir: &Path) -> Result<PathBuf, String> {
    #[cfg(unix)]
    {
        super::unix::extract_binary(bytes, dir)
    }
    #[cfg(windows)]
    {
        super::windows::extract_binary(bytes, dir)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (bytes, dir);
        Err("Prebuilt updates are not available for this platform".to_string())
    }
}

pub(super) fn replace_binary(target_dir: &Path, new_binary: &Path) -> Result<PathBuf, String> {
    #[cfg(unix)]
    {
        super::unix::replace_binary(target_dir, new_binary)
    }
    #[cfg(windows)]
    {
        super::windows::replace_binary(target_dir, new_binary)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (target_dir, new_binary);
        Err("Prebuilt updates are not available for this platform".to_string())
    }
}
