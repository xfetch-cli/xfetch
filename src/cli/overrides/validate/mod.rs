mod flags;
mod options;

use crate::cli::args::Cli;
use crate::error::XFetchError;

pub fn validate(cli: &Cli) -> Result<(), XFetchError> {
    flags::validate(cli)?;
    options::validate(cli)
}
