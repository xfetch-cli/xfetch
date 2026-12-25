use crate::cli::args::Cli;
use crate::cli::modules;
use crate::config::resolve_theme_path;
use crate::error::XFetchError;

use super::super::build::build;

pub(super) fn validate(cli: &Cli) -> Result<(), XFetchError> {
    if let Some(layout) = &cli.layout
        && !cli.gen_config
        && !crate::ui::is_known_layout(layout)
    {
        return Err(XFetchError::Usage(format!(
            "unknown layout '{}'. Run 'xfetch --list-layouts' to see the accepted names.",
            layout
        )));
    }

    if let Some(theme) = &cli.theme
        && !cli.gen_config
        && resolve_theme_path(theme).is_none()
    {
        return Err(XFetchError::Config(format!(
            "theme '{}' not found. Run 'xfetch theme list' to see installed themes.",
            theme
        )));
    }

    if cli.modules.is_some() && build(cli).modules.is_none() {
        return Err(XFetchError::Usage(
            "--modules needs at least one module key.".to_string(),
        ));
    }

    if !cli.get.is_empty() && cli.command.is_some() {
        return Err(XFetchError::Usage(
            "--get only applies to the default fetch; drop the subcommand.".to_string(),
        ));
    }

    if cli.template.is_some() && cli.format.is_some() {
        return Err(XFetchError::Usage(
            "use either --template or --format, not both.".to_string(),
        ));
    }

    if cli.json && (cli.template.is_some() || cli.format.is_some()) {
        return Err(XFetchError::Usage(
            "use either --json or --template/--format, not both.".to_string(),
        ));
    }

    if !cli.get.is_empty() && (cli.template.is_some() || cli.format.is_some()) {
        return Err(XFetchError::Usage(
            "use either --get or --template/--format, not both.".to_string(),
        ));
    }

    if (cli.template.is_some() || cli.format.is_some()) && cli.command.is_some() {
        return Err(XFetchError::Usage(
            "--template/--format only apply to the default fetch; drop the subcommand.".to_string(),
        ));
    }

    for key in &cli.get {
        if !modules::is_known(key) && !matches!(key.as_str(), "version" | "name") {
            return Err(XFetchError::NotFound(format!(
                "unknown module key '{}'. Run 'xfetch --list-modules'.",
                key
            )));
        }
    }

    Ok(())
}
