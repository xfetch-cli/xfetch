use crate::cli::args::Cli;
use crate::cli::output;
use crate::error::XFetchError;
use crate::runtime;
use std::path::PathBuf;

pub(super) fn run_rollback(
    check: bool,
    prebuilt: bool,
    bin_dir: Option<String>,
    cli: &Cli,
) -> Result<(), XFetchError> {
    if check || prebuilt {
        return Err(XFetchError::Usage(
            "--rollback cannot be combined with --check or --prebuilt".to_string(),
        ));
    }
    let path = crate::update::rollback(bin_dir.map(PathBuf::from)).map_err(XFetchError::Update)?;
    if cli.json {
        return output::print_json(&serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "status": "rolled-back",
            "path": path.display().to_string(),
        }));
    }
    runtime::info(format!("Rolled back xfetch binary: {}", path.display()));
    Ok(())
}
