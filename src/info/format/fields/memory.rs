use std::collections::HashMap;

/// Memory/swap fields derived from the default value
/// (`"2.27 GiB / 7.74 GiB (29%)"`): `{used}` and `{total}` (with unit) and
/// `{percent}` as a bare number.
pub(crate) fn mem_fields(value: &str) -> HashMap<String, String> {
    let mut fields = HashMap::new();
    if let Some((used, total, percent)) = parse_mem_pair(value) {
        fields.insert("used".to_string(), used);
        fields.insert("total".to_string(), total);
        fields.insert("percent".to_string(), percent);
    }
    fields
}

/// Disk fields derived from the default value
/// (`"0.00 GiB / 3.87 GiB (0%) - overlay"`): the memory fields plus
/// `{fs}` (filesystem name, when shown).
pub(crate) fn disk_fields(value: &str) -> HashMap<String, String> {
    let mut fields = HashMap::new();
    if let Some((mem, fs)) = value.rsplit_once(" - ") {
        if let Some((used, total, percent)) = parse_mem_pair(mem) {
            fields.insert("used".to_string(), used);
            fields.insert("total".to_string(), total);
            fields.insert("percent".to_string(), percent);
        }
        fields.insert("fs".to_string(), fs.trim().to_string());
    } else if let Some((used, total, percent)) = parse_mem_pair(value) {
        fields.insert("used".to_string(), used);
        fields.insert("total".to_string(), total);
        fields.insert("percent".to_string(), percent);
    }
    fields
}

/// Splits a memory-style value (`"2.27 GiB / 7.74 GiB (29%)"`) into
/// `(used, total, percent)`.
pub(crate) fn parse_mem_pair(value: &str) -> Option<(String, String, String)> {
    let (used, rest) = value.split_once(" / ")?;
    let mut tokens = rest.split_whitespace();
    let mut total_parts = Vec::new();
    let percent = loop {
        let tok = tokens.next()?;
        if tok.starts_with('(') {
            break tok
                .trim_start_matches('(')
                .trim_end_matches(')')
                .trim_end_matches('%')
                .to_string();
        }
        total_parts.push(tok);
    };
    Some((used.trim().to_string(), total_parts.join(" "), percent))
}
