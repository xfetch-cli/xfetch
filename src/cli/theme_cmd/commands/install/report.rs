use crate::cli::output;
use crate::error::XFetchError;
use crate::runtime;

pub(super) fn report_results(
    check: bool,
    json: bool,
    results: &[serde_json::Value],
) -> Result<(), XFetchError> {
    if json {
        output::print_json(&serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "check": check,
            "themes": results,
        }))?;
    } else if check {
        if results.is_empty() {
            runtime::info("No matching themes to check.");
        }
        for result in results {
            let name = result["name"].as_str().unwrap_or("?");
            let installed = result["installed"].as_str().unwrap_or("not installed");
            let available = result["available"].as_str().unwrap_or("?");
            let flag = if result["update_available"].as_bool().unwrap_or(false) {
                "update available"
            } else {
                "up to date"
            };
            println!("{name}: {installed} -> {available} ({flag})");
        }
    } else {
        for result in results {
            let name = result["name"].as_str().unwrap_or("?");
            let status = result["status"].as_str().unwrap_or("updated");
            runtime::info(format!("{name}: {status}"));
        }
    }
    Ok(())
}
