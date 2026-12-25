use crate::addons::model::AddonKind;

pub(super) fn default_repo(kind: AddonKind) -> Option<String> {
    match kind {
        AddonKind::Plugin => Some(crate::plugins::default_plugin_repo()),
        AddonKind::Effect => Some(crate::effects::default_effect_repo()),
        AddonKind::Extension => Some(crate::extensions::DEFAULT_EXTENSION_REPO.to_string()),
        AddonKind::Command => Some(crate::commands::default_command_repo()),
        AddonKind::Layer => Some(crate::layers::default_layer_repo()),
    }
}

/// Builds the raw GitHub base URL for a repository and reference.
pub(super) fn raw_base(repo: &str, reference: &str) -> Option<String> {
    let repo = repo.trim_end_matches('/').trim_end_matches(".git");
    let rest = repo.strip_prefix("https://github.com/")?;
    let mut parts = rest.split('/');
    let owner = parts.next()?;
    let name = parts.next()?;
    if parts.next().is_some() || owner.is_empty() || name.is_empty() {
        return None;
    }
    if !safe_reference(reference) {
        return None;
    }
    Some(format!(
        "https://raw.githubusercontent.com/{}/{}/{}",
        owner, name, reference
    ))
}

fn safe_reference(reference: &str) -> bool {
    !reference.is_empty()
        && !reference.contains("..")
        && !reference.contains('?')
        && !reference.contains('#')
        && !reference.contains('\\')
        && !reference
            .chars()
            .any(|ch| ch.is_control() || ch.is_whitespace())
}

pub(super) fn repo_file_url(base: &str, path: &str, file: &str) -> String {
    if path.is_empty() {
        format!("{base}/{file}")
    } else {
        format!("{base}/{path}/{file}")
    }
}

pub(super) fn safe_repo_path(path: &str) -> Result<String, String> {
    let path = path.trim_matches('/');
    if path.is_empty() {
        return Err("Catalog entry has an empty path".to_string());
    }
    if path == "." {
        return Ok(String::new());
    }
    let mut parts = Vec::new();
    for part in path.split('/') {
        if part.is_empty() || part == "." || part == ".." || part.contains('\\') {
            return Err(format!("Invalid catalog path '{}'", path));
        }
        parts.push(part);
    }
    Ok(parts.join("/"))
}
