use super::super::super::registry::{ThemeIndex, fetch_index};
use crate::error::XFetchError;
use crate::themes::list_themes;

use super::report::report_results;
use super::target::update_one;

pub(crate) fn update(
    name: Option<&str>,
    all: bool,
    check: bool,
    force: bool,
    json: bool,
) -> Result<(), XFetchError> {
    if all && name.is_some() {
        return Err(XFetchError::Usage(
            "use either a theme name or --all, not both".to_string(),
        ));
    }
    if !all && name.is_none() {
        return Err(XFetchError::Usage(
            "specify a theme name or use --all".to_string(),
        ));
    }

    let index = fetch_index()?;
    let targets = select_targets(all, name, &index)?;

    let mut results = Vec::new();
    let mut any_update = false;
    for target in targets {
        let (result, update_available) = update_one(&index, &target, check, force)?;
        any_update |= update_available;
        results.push(result);
    }

    report_results(check, json, &results)?;

    if check && any_update {
        return Err(XFetchError::Exit(crate::error::EXIT_GENERIC));
    }
    Ok(())
}

fn select_targets(
    all: bool,
    name: Option<&str>,
    index: &ThemeIndex,
) -> Result<Vec<String>, XFetchError> {
    if all {
        Ok(list_themes()
            .map_err(XFetchError::Config)?
            .into_iter()
            .map(|(name, _)| name)
            .filter(|name| index.themes.iter().any(|entry| &entry.name == name))
            .collect())
    } else {
        Ok(vec![name.expect("validated above").to_string()])
    }
}
