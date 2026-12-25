use crate::cli::args::Cli;
use crate::error::XFetchError;

pub(super) fn template_source(cli: &Cli) -> Result<Option<String>, XFetchError> {
    if let Some(template) = &cli.format {
        return Ok(Some(template.clone()));
    }
    if let Some(path) = &cli.template {
        let content = std::fs::read_to_string(path).map_err(|err| {
            XFetchError::Config(format!("cannot read template '{}': {}", path, err))
        })?;
        return Ok(Some(content));
    }
    Ok(None)
}
