/// Trailing VRAM token of a GPU name (`"6GB"`, `"12 GB"`, `"4GiB"`), when
/// present.
pub fn trailing_vram(name: &str) -> Option<String> {
    let last = name.split_whitespace().last()?;
    let upper = last.to_ascii_uppercase();
    let digits = upper.trim_end_matches(|c: char| c.is_ascii_alphabetic());
    if (upper.ends_with("GB") || upper.ends_with("GIB") || upper.ends_with("MB"))
        && !digits.is_empty()
        && digits.chars().all(|c| c.is_ascii_digit() || c == '.')
    {
        Some(last.to_string())
    } else {
        None
    }
}

/// Best-effort model name: the device name without its vendor word, common
/// product-line prefixes (`GeForce`, `Radeon`, ...) and the trailing VRAM.
/// May equal the name when nothing matches — never empty when `name` is not.
pub fn model_from_name(name: &str, vendor: Option<&str>) -> String {
    let mut m = name.trim().to_string();
    if let Some(v) = vendor {
        for word in v.split_whitespace() {
            let lower = m.to_lowercase();
            if (lower == word.to_lowercase()
                || lower.starts_with(&format!("{} ", word.to_lowercase())))
                && let Some(stripped) = m.split_once(' ').map(|(_, rest)| rest)
            {
                m = stripped.to_string();
            }
        }
    }
    for prefix in [
        "GeForce ",
        "Geforce ",
        "Radeon ",
        "Iris ",
        "UHD Graphics ",
        "HD Graphics ",
    ] {
        if let Some(stripped) = m.strip_prefix(prefix) {
            m = stripped.to_string();
            break;
        }
    }
    if let Some(vram) = trailing_vram(&m)
        && let Some(stripped) = m.trim_end().strip_suffix(&vram)
    {
        m = stripped.trim().to_string();
    }
    m
}
