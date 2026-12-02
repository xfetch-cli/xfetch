use super::push;
use crate::cli::doctor::report::Status;
use crate::runtime;
use std::time::Duration;

pub(crate) fn check_network(checks: &mut Vec<crate::cli::doctor::Check>) {
    if runtime::offline() {
        push(
            checks,
            "network",
            "checks",
            Status::Warn,
            "skipped because --offline is set".to_string(),
        );
        return;
    }

    let urls = [
        (
            "plugins catalog",
            "https://raw.githubusercontent.com/xfetch-cli/plugins/main/index.json",
        ),
        (
            "effects catalog",
            "https://raw.githubusercontent.com/xfetch-cli/effects/main/index.json",
        ),
        (
            "extensions catalog",
            "https://raw.githubusercontent.com/xfetch-cli/extensions/main/index.json",
        ),
        (
            "update API",
            "https://api.github.com/repos/xfetch-cli/xfetch/releases/latest",
        ),
    ];

    for (name, url) in urls {
        match probe(url) {
            Ok(status) if (200..300).contains(&status) => push(
                checks,
                "network",
                name,
                Status::Ok,
                format!("HTTP {status}"),
            ),
            Ok(status) => push(
                checks,
                "network",
                name,
                Status::Warn,
                format!("HTTP {status}"),
            ),
            Err(err) => push(checks, "network", name, Status::Fail, err),
        }
    }
}

fn probe(url: &str) -> Result<u16, String> {
    let response = ureq::get(url)
        .config()
        .timeout_global(Some(Duration::from_secs(4)))
        .build()
        .call()
        .map_err(|err| err.to_string())?;
    Ok(response.status().as_u16())
}
