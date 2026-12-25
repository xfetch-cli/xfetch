use crate::cli::args::Cli;
use crate::error::XFetchError;

pub fn run(
    _check: bool,
    _prebuilt: bool,
    _bin_dir: Option<String>,
    _yes: bool,
    _rollback: bool,
    _cli: &Cli,
) -> Result<(), XFetchError> {
    Err(XFetchError::Update(
        "This xfetch binary was built without the 'update' feature.".to_string(),
    ))
}
