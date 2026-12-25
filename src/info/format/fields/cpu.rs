use std::collections::HashMap;

/// CPU fields derived from the default CPU value, e.g.
/// `"Intel(R) Core(TM) i5-7400 CPU @ 3.00GHz (4) @ 3.00 GHz"`:
/// `{brand}` raw, `{model}` cleaned (`"Intel Core i5-7400"`), `{cores}` and
/// `{freq}` (`"3.00 GHz"`).
pub(crate) fn cpu_fields(value: &str) -> HashMap<String, String> {
    let mut fields = HashMap::new();
    fields.insert("brand".to_string(), value.to_string());

    let mut brand = value;
    if let Some(start) = value.find(" (") {
        let rest = &value[start + 2..];
        if let Some(end) = rest.find(')')
            && let Some(cores) = rest[..end].split('@').next().map(str::trim)
            && !cores.is_empty()
            && cores.chars().all(|c| c.is_ascii_digit())
        {
            fields.insert("cores".to_string(), cores.to_string());
            if let Some(freq) = rest[end + 1..]
                .trim_start()
                .strip_prefix('@')
                .map(str::trim)
                .filter(|f| !f.is_empty())
            {
                fields.insert("freq".to_string(), freq.to_string());
            }
            brand = &value[..start];
        }
    }

    let mut model = brand
        .replace("(R)", "")
        .replace("(r)", "")
        .replace("(TM)", "")
        .replace("(tm)", "")
        .replace("(C)", "")
        .replace("(c)", "");
    if let Some(cpu_at) = model.find(" CPU @") {
        model.truncate(cpu_at);
    }
    for suffix in [
        " 64-Core Processor",
        " 32-Core Processor",
        " 24-Core Processor",
        " 16-Core Processor",
        " 12-Core Processor",
        " 8-Core Processor",
        " 6-Core Processor",
        " 4-Core Processor",
        " 2-Core Processor",
        " Processor",
    ] {
        if let Some(stripped) = model.strip_suffix(suffix) {
            model = stripped.to_string();
            break;
        }
    }
    let model = model.replace("  ", " ").trim().to_string();
    fields.insert("model".to_string(), model);
    fields
}
