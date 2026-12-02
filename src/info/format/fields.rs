use std::collections::HashMap;

/// Fields every module exposes: the module key and its current value.
pub(crate) fn base_fields(key: &str, value: &str) -> HashMap<String, String> {
    let mut fields = HashMap::new();
    fields.insert("key".to_string(), key.to_string());
    fields.insert("value".to_string(), value.to_string());
    fields
}

pub(crate) fn module_fields(key: &str, value: &str) -> HashMap<String, String> {
    match key {
        "cpu" => cpu_fields(value),
        "memory" | "swap" => mem_fields(value),
        "disk" => disk_fields(value),
        "os" => os_fields(value),
        "uptime" => uptime_fields(value),
        "battery" => battery_fields(value),
        "datetime" => datetime_fields(value),
        _ => HashMap::new(),
    }
}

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

/// OS fields derived from the decorated OS value
/// (`"Ubuntu 24.04 x86_64 (WSL)"`): `{distro}`, `{version}`, `{arch}` and
/// `{wsl}` (only when the WSL decoration is present).
pub(crate) fn os_fields(value: &str) -> HashMap<String, String> {
    let mut fields = HashMap::new();
    let mut base = value;
    if let Some(wsl_start) = value.find(" (WSL")
        && value[wsl_start..].ends_with(')')
    {
        let detail = value[wsl_start + 5..value.len() - 1].trim();
        let wsl = if detail.is_empty() {
            "WSL".to_string()
        } else {
            format!("WSL {}", detail)
        };
        fields.insert("wsl".to_string(), wsl);
        base = &value[..wsl_start];
    }
    let mut rest = base;
    if let Some((head, tail)) = base.rsplit_once(' ')
        && KNOWN_ARCHS.contains(&tail)
    {
        fields.insert("arch".to_string(), tail.to_string());
        rest = head;
    }
    if let Some((head, tail)) = rest.rsplit_once(' ')
        && tail.chars().any(|c| c.is_ascii_digit())
    {
        fields.insert("version".to_string(), tail.to_string());
        fields.insert("distro".to_string(), head.to_string());
        return fields;
    }
    fields.insert("distro".to_string(), rest.to_string());
    fields
}

/// Uptime fields derived from the default value (`"26 hours, 3 mins"`):
/// `{days}`, `{hours}` and `{mins}` (days are derived from the hour count).
pub(crate) fn uptime_fields(value: &str) -> HashMap<String, String> {
    let mut fields = HashMap::new();
    let mut hours = None;
    let mut mins = None;
    for part in value.split(", ") {
        let mut tokens = part.split_whitespace();
        let n = tokens.next().and_then(|t| t.parse::<u64>().ok());
        match tokens.next() {
            Some(unit) if unit.starts_with("hour") => hours = n,
            Some(unit) if unit.starts_with("min") => mins = n,
            _ => {}
        }
    }
    if let (Some(h), Some(m)) = (hours, mins) {
        fields.insert("days".to_string(), (h / 24).to_string());
        fields.insert("hours".to_string(), (h % 24).to_string());
        fields.insert("mins".to_string(), m.to_string());
    }
    fields
}

/// Battery fields derived from the default value (`"85% [Charging]"`):
/// `{percent}` (bare number) and `{state}`.
pub(crate) fn battery_fields(value: &str) -> HashMap<String, String> {
    let mut fields = HashMap::new();
    if let Some(open) = value.find('[')
        && let Some(close) = value[open..].find(']')
    {
        let state = value[open + 1..open + close].trim();
        let percent = value[..open].trim().trim_end_matches('%');
        if !state.is_empty() {
            fields.insert("state".to_string(), state.to_string());
        }
        if !percent.is_empty() && percent.chars().all(|c| c.is_ascii_digit()) {
            fields.insert("percent".to_string(), percent.to_string());
        }
    }
    fields
}

/// Datetime fields derived from the default value (`"2026-08-20 12:34:56"`):
/// `{date}` and `{time}`.
pub(crate) fn datetime_fields(value: &str) -> HashMap<String, String> {
    let mut fields = HashMap::new();
    if let Some((date, time)) = value.split_once(' ')
        && date.chars().filter(|c| *c == '-').count() == 2
    {
        fields.insert("date".to_string(), date.to_string());
        fields.insert("time".to_string(), time.to_string());
    }
    fields
}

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

const KNOWN_ARCHS: &[&str] = &[
    "x86_64", "i686", "x86", "aarch64", "arm64", "armv7l", "armv6l", "riscv64", "ppc64le", "s390x",
];
