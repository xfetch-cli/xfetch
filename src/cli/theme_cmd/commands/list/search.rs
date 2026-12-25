use super::super::super::registry::fetch_index;
use crate::cli::output;
use crate::error::XFetchError;

pub(crate) fn search(query: Option<&str>, json: bool) -> Result<(), XFetchError> {
    let index = fetch_index()?;
    let query = query.map(|query| query.to_ascii_lowercase());
    let entries: Vec<_> = index
        .themes
        .iter()
        .filter(|entry| {
            let Some(query) = &query else {
                return true;
            };
            entry.name.to_ascii_lowercase().contains(query)
                || entry.description.to_ascii_lowercase().contains(query)
                || entry
                    .tags
                    .iter()
                    .any(|tag| tag.to_ascii_lowercase().contains(query))
        })
        .collect();

    if json {
        return output::print_json(&serde_json::json!({
            "schema_version": output::JSON_SCHEMA_VERSION,
            "themes": entries,
        }));
    }

    println!(
        "{:<20} {:<10} {:<10} DESCRIPTION",
        "NAME", "VERSION", "AUTHOR"
    );
    for entry in entries {
        println!(
            "{:<20} {:<10} {:<10} {}",
            entry.name, entry.version, entry.author, entry.description
        );
    }
    Ok(())
}
