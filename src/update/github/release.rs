use super::client::Client;
use super::types::{Asset, Release};
use semver::Version;
use serde::Deserialize;
use std::time::Duration;

#[derive(Debug, Deserialize)]
struct WireRelease {
    tag_name: String,
    #[serde(default)]
    assets: Vec<WireAsset>,
}

#[derive(Debug, Deserialize)]
struct WireAsset {
    name: String,
    browser_download_url: String,
}

/// Fetches and parses the latest release.
pub fn fetch_latest(client: &Client, api_url: &str) -> Result<Release, String> {
    let body = client.get_text(api_url, 1024 * 1024, Duration::from_secs(20))?;
    parse_release(&body)
}

/// Parses the release JSON returned by the GitHub API.
pub fn parse_release(body: &str) -> Result<Release, String> {
    let wire: WireRelease =
        serde_json::from_str(body).map_err(|err| format!("Invalid release JSON: {}", err))?;

    let version_text = wire.tag_name.trim_start_matches('v');
    let version = Version::parse(version_text)
        .map_err(|err| format!("Invalid release tag '{}': {}", wire.tag_name, err))?;

    let assets = wire
        .assets
        .into_iter()
        .map(|asset| Asset {
            name: asset.name,
            url: asset.browser_download_url,
        })
        .collect();

    Ok(Release {
        tag: wire.tag_name,
        version,
        assets,
    })
}
