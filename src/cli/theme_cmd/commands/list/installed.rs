use super::super::super::registry::read_meta;
use crate::cli::args::Cli;
use crate::cli::output;
use crate::error::XFetchError;
use crate::themes::list_themes;

pub(crate) fn list(cli: &Cli) -> Result<(), XFetchError> {
    let themes = list_themes().map_err(XFetchError::Config)?;
    if cli.json {
        let entries: Vec<serde_json::Value> = themes
            .iter()
            .map(|(name, path)| {
                let meta = read_meta(name);
                serde_json::json!({
                    "name": name,
                    "path": path.display().to_string(),
                    "version": meta.as_ref().map(|meta| meta.version.clone()),
                    "source": meta.as_ref().map(|meta| meta.source.clone()),
                    "installed_unix": meta.as_ref().map(|meta| meta.installed_unix),
                })
            })
            .collect();
        return output::print_json(&serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "themes": entries,
        }));
    }
    if themes.is_empty() {
        println!("No themes installed.");
        println!(
            "Theme directory: {}",
            crate::config::default_themes_dir().display()
        );
    } else {
        println!("Available themes:");
        for (name, path) in &themes {
            let version = read_meta(name)
                .map(|meta| format!(" v{}", meta.version))
                .unwrap_or_default();
            println!("  {}{}  ({})", name, version, path.display());
        }
    }
    Ok(())
}
