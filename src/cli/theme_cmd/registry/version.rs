use semver::Version;

pub(crate) fn version_newer(installed: Option<&str>, available: &str) -> bool {
    let Some(installed) = installed else {
        return true;
    };
    match (
        Version::parse(installed.trim_start_matches('v')),
        Version::parse(available.trim_start_matches('v')),
    ) {
        (Ok(installed), Ok(available)) => available > installed,
        _ => installed != available,
    }
}
