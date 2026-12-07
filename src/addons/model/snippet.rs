use super::kind::AddonKind;

/// Snippet for an addon whose manifest kind may be unknown (for example a
/// native plugin installed without a sidecar).
pub fn config_snippet(kind: AddonKind, name: &str, manifest_kind: Option<&str>) -> Vec<String> {
    match kind {
        AddonKind::Plugin => plugin_snippet(name, manifest_kind),
        AddonKind::Effect => vec![
            "\"effects\": [".to_string(),
            format!("    {{ \"plugin\": \"{name}\" }}"),
            "]".to_string(),
        ],
        AddonKind::Extension => vec![
            "\"config_providers\": [".to_string(),
            format!("    {{ \"extension\": \"{name}\" }}"),
            "]".to_string(),
        ],
        AddonKind::Command => vec![format!(
            "No config needed; run it with: xfetch run {name} -- <args>"
        )],
        AddonKind::Layer => vec![
            format!("Run its command with: xfetch {name} -- <args>"),
            String::new(),
            "Enable fetch hooks with:".to_string(),
            "\"layers\": [".to_string(),
            format!("    {{ \"layer\": \"{name}\", \"hooks\": [\"pre_fetch\", \"post_render\"] }}"),
            "]".to_string(),
        ],
    }
}

fn plugin_snippet(name: &str, manifest_kind: Option<&str>) -> Vec<String> {
    let info = vec![
        "\"info_plugins\": [".to_string(),
        format!("    {{ \"plugin\": \"{name}\" }}"),
        "],".to_string(),
        "\"modules\": [".to_string(),
        "    ...,".to_string(),
        format!("    \"plugin:{name}\""),
        "]".to_string(),
    ];
    let logo = vec![
        "\"logo_animation\": {".to_string(),
        format!("    \"plugin\": \"{name}\""),
        "}".to_string(),
    ];

    match manifest_kind {
        Some("logo_animation") => logo,
        Some("info_provider") => info,
        _ => {
            let mut lines = vec!["Info provider:".to_string()];
            lines.extend(info.into_iter().map(|line| format!("  {line}")));
            lines.push(String::new());
            lines.push("Logo animation:".to_string());
            lines.extend(logo.into_iter().map(|line| format!("  {line}")));
            lines
        }
    }
}
