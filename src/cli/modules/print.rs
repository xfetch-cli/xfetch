use crate::error::XFetchError;

use super::MODULES;

pub fn print_modules(json: bool) -> Result<(), XFetchError> {
    if json {
        let output = serde_json::to_string_pretty(MODULES)
            .map_err(|err| XFetchError::Fatal(err.to_string()))?;
        println!("{output}");
        return Ok(());
    }

    println!("{:<18} {:<20} DESCRIPTION", "KEY", "PLATFORMS");
    for module in MODULES {
        println!(
            "{:<18} {:<20} {}",
            module.key, module.platforms, module.description
        );
    }
    Ok(())
}
