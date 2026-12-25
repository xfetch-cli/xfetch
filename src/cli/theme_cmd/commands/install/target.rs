use super::super::super::registry::{
    ThemeIndex, fetch_theme, find_entry, read_meta, theme_path, version_newer, write_meta,
    write_theme,
};
use crate::error::XFetchError;

pub(super) fn update_one(
    index: &ThemeIndex,
    target: &str,
    check: bool,
    force: bool,
) -> Result<(serde_json::Value, bool), XFetchError> {
    let entry = find_entry(index, target)?;
    let meta = read_meta(&entry.name);
    let installed = meta.as_ref().map(|meta| meta.version.clone());
    let update_available =
        force || installed.is_none() || version_newer(installed.as_deref(), &entry.version);

    if check {
        return Ok((
            serde_json::json!({
                "name": entry.name,
                "installed": installed,
                "available": entry.version,
                "update_available": update_available,
            }),
            update_available,
        ));
    }

    if !update_available {
        return Ok((
            serde_json::json!({
                "name": entry.name,
                "installed": installed,
                "available": entry.version,
                "update_available": false,
                "status": "up-to-date",
            }),
            false,
        ));
    }

    let content = fetch_theme(index, entry)?;
    write_theme(&theme_path(&entry.name), &content)?;
    write_meta(entry).map_err(XFetchError::Config)?;
    Ok((
        serde_json::json!({
            "name": entry.name,
            "installed": installed,
            "available": entry.version,
            "update_available": true,
            "status": "updated",
        }),
        true,
    ))
}
