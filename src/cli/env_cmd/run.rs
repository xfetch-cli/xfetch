use super::collect::collect;
use crate::error::XFetchError;

pub fn run(config_path: Option<String>, json: bool) -> Result<(), XFetchError> {
    let value = collect(config_path);
    if json {
        return crate::cli::output::print_json(&value);
    }

    println!("[build]");
    println!(
        "version:        {}",
        value["build"]["version"].as_str().unwrap_or("?")
    );
    println!(
        "target:         {} {}",
        value["build"]["target"]["os"].as_str().unwrap_or("?"),
        value["build"]["target"]["arch"].as_str().unwrap_or("?")
    );
    println!(
        "profile:        {}",
        value["build"]["profile"].as_str().unwrap_or("?")
    );

    println!();
    println!("[platform]");
    if let Some(details) = value["platform"]["details"].as_array() {
        for detail in details {
            println!(
                "  {:<22} {}",
                detail["name"].as_str().unwrap_or("?"),
                detail["value"].as_str().unwrap_or("?")
            );
        }
    }

    println!();
    println!("[environment]");
    if let Some(environment) = value["environment"].as_object() {
        for (key, value) in environment {
            println!("  {:<22} {}", key, value.as_str().unwrap_or("?"));
        }
    }

    println!();
    println!("[settings]");
    if let Some(settings) = value["settings"].as_object() {
        for (key, value) in settings {
            println!("  {:<22} {}", key, value);
        }
    }

    println!();
    println!("[paths]");
    if let Some(paths) = value["paths"].as_object() {
        for (key, value) in paths {
            if key == "schema_version" {
                continue;
            }
            println!("  {:<22} {}", key, value.as_str().unwrap_or("-"));
        }
    }
    Ok(())
}
