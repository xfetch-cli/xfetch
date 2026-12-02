use crate::cli::backup_cmd::BackupFile;
use crate::error::XFetchError;
use base64::Engine;
use base64::engine::general_purpose::STANDARD as BASE64;

use super::plan::restore_file_limit;

pub(super) fn decode_restore_file(file: &BackupFile) -> Result<Vec<u8>, XFetchError> {
    let bytes = if file.encoding.as_deref() == Some("base64") {
        BASE64.decode(file.content.as_bytes()).map_err(|err| {
            XFetchError::Config(format!(
                "cannot decode '{}' from the backup: {}",
                file.path, err
            ))
        })?
    } else {
        file.content.as_bytes().to_vec()
    };
    if bytes.len() as u64 > restore_file_limit(&file.role) {
        return Err(XFetchError::Config(format!(
            "refusing to restore '{}': decoded size exceeds the role limit",
            file.path
        )));
    }
    Ok(bytes)
}
