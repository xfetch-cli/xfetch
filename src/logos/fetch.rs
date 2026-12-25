use super::constants::{FETCH_TIMEOUT, MAX_FETCH_BYTES};
use super::model::{LogoEntry, LogoIndex, logos_base_url};
use super::validate::validate_art;

pub fn fetch_index() -> Result<LogoIndex, String> {
    if crate::runtime::offline() {
        return Err("network access is disabled by --offline".to_string());
    }
    let text = fetch_text(&format!("{}/logos.json", logos_base_url()), MAX_FETCH_BYTES)
        .ok_or_else(|| "failed to fetch the logo index".to_string())?;
    serde_json::from_str(&text).map_err(|err| format!("invalid logo index: {err}"))
}

pub fn fetch_art(entry: &LogoEntry) -> Result<String, String> {
    if crate::runtime::offline() {
        return Err("network access is disabled by --offline".to_string());
    }
    let art = fetch_text(
        &format!("{}/{}", logos_base_url(), entry.file),
        MAX_FETCH_BYTES,
    )
    .ok_or_else(|| format!("failed to fetch '{}'", entry.file))?;
    if validate_art(&art) {
        Ok(art)
    } else {
        Err(format!("'{}' is not a valid logo", entry.file))
    }
}

pub(super) fn fetch_text(url: &str, limit: u64) -> Option<String> {
    crate::net::require_secure_url(url).ok()?;
    let mut response = ureq::get(url)
        .config()
        .timeout_global(Some(FETCH_TIMEOUT))
        .http_status_as_error(false)
        .build()
        .call()
        .ok()?;
    if !(200..300).contains(&response.status().as_u16()) {
        return None;
    }
    response
        .body_mut()
        .with_config()
        .limit(limit)
        .read_to_string()
        .ok()
}
