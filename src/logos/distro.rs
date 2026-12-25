use super::constants::MAX_FETCH_BYTES;
use super::fetch::fetch_text;
use super::model::{LogoIndex, logos_base_url, resolve_entry};
use super::validate::validate_art;

/// Fetches the ASCII art for the logo to embed: the `logo_override` (e.g. the
/// `--logo` flag) when given — resolved on its own, no ID_LIKE fallback — or
/// the detected OS/distro otherwise. Returns `(resolved entry id, art)`;
/// `None` on any failure (callers fall back to the default logo).
pub fn fetch_distro_logo(logo_override: Option<&str>) -> Option<(String, String)> {
    if crate::runtime::offline() {
        return None;
    }
    let (detected_id, id_like) = crate::info::platform::detect_os_ids();
    let (query_id, query_like) = match logo_override {
        Some(override_id) => (override_id, Vec::new()),
        None => (detected_id.as_str(), id_like),
    };
    let category = crate::info::platform::logo_category();
    let index: LogoIndex = fetch_text(&format!("{}/logos.json", logos_base_url()), MAX_FETCH_BYTES)
        .and_then(|s| serde_json::from_str(&s).ok())?;
    let entry = resolve_entry(&index, query_id, &query_like);
    let art_path = entry
        .map(|e| e.file.clone())
        .or_else(|| index.defaults.get(category).cloned())?;
    let art = fetch_text(&format!("{}/{art_path}", logos_base_url()), MAX_FETCH_BYTES)?;
    let resolved_id = match &entry {
        Some(e) => e.id.clone(),
        None if logo_override.is_some() => {
            eprintln!(
                "Warning: logo '{}' is not in the catalog; using the generic {} logo.",
                query_id, category
            );
            "default".to_string()
        }
        None => query_id.to_string(),
    };
    validate_art(&art).then_some((resolved_id, art))
}
