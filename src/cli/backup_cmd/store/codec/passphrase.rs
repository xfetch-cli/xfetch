use crate::error::XFetchError;
use std::fs;

pub(crate) fn read_optional_passphrase(file: Option<&str>) -> Result<Option<String>, XFetchError> {
    if let Some(file) = file {
        let text = fs::read_to_string(file).map_err(|err| {
            XFetchError::Config(format!("cannot read passphrase '{}': {}", file, err))
        })?;
        let passphrase = text.trim_end_matches(['\r', '\n']).to_string();
        if passphrase.is_empty() {
            return Err(XFetchError::Config(
                "the passphrase file is empty".to_string(),
            ));
        }
        return Ok(Some(passphrase));
    }
    match std::env::var("XFETCH_BACKUP_PASSPHRASE") {
        Ok(passphrase) if !passphrase.is_empty() => Ok(Some(passphrase)),
        _ => Ok(None),
    }
}

pub(crate) fn read_passphrase(file: Option<&str>) -> Result<String, XFetchError> {
    read_optional_passphrase(file)?.ok_or_else(|| {
        XFetchError::Usage("set XFETCH_BACKUP_PASSPHRASE or pass --passphrase-file".to_string())
    })
}
