use super::super::MAX_ASSET;
use crate::update::platform::binary_name;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use zip::ZipArchive;

/// Extracts `xfetch.exe` from the release zip into a temporary file.
pub(crate) fn extract_binary(bytes: &[u8], dir: &Path) -> Result<PathBuf, String> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))
        .map_err(|err| format!("Invalid release archive: {}", err))?;
    let tmp = dir.join(format!(".xfetch-update-{}.exe", std::process::id()));

    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|err| format!("Invalid archive entry: {}", err))?;
        if entry.is_dir() {
            continue;
        }
        let name = entry
            .name()
            .map_err(|err| format!("Invalid archive entry name: {}", err))?;
        if Path::new(name.as_ref())
            .file_name()
            .and_then(|name| name.to_str())
            != Some(binary_name())
        {
            continue;
        }
        if entry.size() > MAX_ASSET as u64 {
            return Err("The release binary exceeds the size limit".to_string());
        }

        let mut file = fs::File::create(&tmp)
            .map_err(|err| format!("Cannot create '{}': {}", tmp.display(), err))?;
        std::io::copy(&mut entry, &mut file)
            .map_err(|err| format!("Failed to extract the binary: {}", err))?;
        let _ = file.sync_all();
        return Ok(tmp);
    }

    let _ = fs::remove_file(&tmp);
    Err("The release archive does not contain the xfetch binary".to_string())
}
