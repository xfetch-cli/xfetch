use crate::cli::args::Cli;
use crate::error::XFetchError;
use crate::update::UpdateOptions;
use std::path::PathBuf;

use super::report::{report_human, report_json};

pub fn run(
    check: bool,
    prebuilt: bool,
    bin_dir: Option<String>,
    yes: bool,
    rollback: bool,
    cli: &Cli,
) -> Result<(), XFetchError> {
    if rollback {
        return super::rollback::run_rollback(check, prebuilt, bin_dir, cli);
    }

    if cli.json && !check {
        return Err(XFetchError::Usage(
            "--json for 'update' requires --check.".to_string(),
        ));
    }

    let options = UpdateOptions {
        check,
        prebuilt,
        bin_dir: bin_dir.map(PathBuf::from),
        yes,
    };
    let outcome = crate::update::run(options).map_err(XFetchError::Update)?;

    if cli.json {
        return report_json(&outcome, check);
    }
    report_human(outcome)
}
