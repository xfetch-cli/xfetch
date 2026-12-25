use std::collections::HashMap;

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

const KNOWN_ARCHS: &[&str] = &[
    "x86_64", "i686", "x86", "aarch64", "arm64", "armv7l", "armv6l", "riscv64", "ppc64le", "s390x",
];
