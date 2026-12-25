use std::time::Duration;

pub(super) fn fetch_text(url: &str, limit: usize) -> Result<String, String> {
    crate::net::require_secure_url(url)?;
    let mut response = ureq::get(url)
        .config()
        .timeout_global(Some(Duration::from_secs(15)))
        .build()
        .call()
        .map_err(|err| format!("failed to fetch '{}': {err}", url))?;
    let status = response.status().as_u16();
    if !(200..300).contains(&status) {
        return Err(format!("failed to fetch '{}': HTTP {status}", url));
    }
    response
        .body_mut()
        .with_config()
        .limit(limit as u64)
        .read_to_string()
        .map_err(|err| format!("failed to read '{}': {err}", url))
}
