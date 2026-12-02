use super::load::{config_dir, default_config_path};
use super::model::Config;
use std::fs;
use std::path::{Path, PathBuf};

/// Writes the built-in defaults as a JSONC config file.
pub fn write_default_config(path: &Path) -> Result<(), String> {
    let value = serde_json::to_value(Config::default())
        .map_err(|err| format!("cannot serialize defaults: {err}"))?;
    let mut text = String::from("// xfetch configuration\n");
    text.push_str(
        &serde_json::to_string_pretty(&value)
            .map_err(|err| format!("cannot serialize defaults: {err}"))?,
    );
    text.push('\n');
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("cannot create '{}': {}", parent.display(), err))?;
    }
    crate::atomic_fs::write_atomic(path, text.as_bytes())
        .map_err(|err| format!("cannot write '{}': {}", path.display(), err))
}

/// Template for `--gen-config`, embedded so the binary has no file
/// dependencies. Ships as the `section` layout (the same default the
/// installers used to copy); `--layout` swaps the layout key.
/// Template for `--gen-config`, embedded so the binary has no file
/// dependencies. Ships as the `section` layout (the same default the
/// installers used to copy); `--layout` swaps the layout key. The
/// template file lives in `src/templates/`.
pub(crate) const GEN_CONFIG_TEMPLATE: &str = include_str!("../templates/config.jsonc");

pub fn generate_config(
    path: Option<String>,
    logo: Option<&str>,
    layout: Option<&str>,
) -> std::io::Result<PathBuf> {
    let config_path = if let Some(p) = path {
        PathBuf::from(p)
    } else {
        default_config_path()
    };

    if let Some(parent) = config_path.parent() {
        fs::create_dir_all(parent)?;
    }

    let mut out = GEN_CONFIG_TEMPLATE.to_string();

    // `--layout`: swap the layout key for a known layout name. The template
    // ships as `section`, so that stays the default.
    if let Some(layout_name) = layout {
        if crate::ui::is_known_layout(layout_name) {
            out = out.replacen(
                "\"layout\": \"section\"",
                &format!("\"layout\": \"{}\"", layout_name),
                1,
            );
        } else {
            eprintln!(
                "Warning: unknown layout '{}'; keeping 'section'.",
                layout_name
            );
        }
    }

    // Best-effort: fetch the ASCII logo of the detected OS/distro (or the
    // explicit `--logo` choice) from the xfetch-cli/logos catalog, persist it
    // locally and point `ascii` at it. On any failure (no network, catalog
    // error, invalid art) the template is written unchanged, keeping the
    // previous behavior — with a warning when the failure was an explicit
    // user request.
    if let Some((distro_id, art)) = crate::logos::fetch_distro_logo(logo) {
        let logos_dir = config_dir().join("xfetch").join("logos");
        fs::create_dir_all(&logos_dir)?;
        let art_path = logos_dir.join(format!("{distro_id}.txt"));
        fs::write(&art_path, art)?;
        if let Ok(art_json) = serde_json::to_string(&art_path.to_string_lossy()) {
            out = out.replacen('{', &format!("{{\n    \"ascii\": {art_json},"), 1);
        }
    } else if let Some(logo_id) = logo {
        eprintln!(
            "Warning: could not fetch logo '{}' (no network or unknown id); using the default config.",
            logo_id
        );
    }

    fs::write(&config_path, out)?;

    Ok(config_path)
}
