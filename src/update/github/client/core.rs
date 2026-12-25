use std::io::Read;
use std::time::Duration;

/// Small HTTP client with xfetch's user agent and optional auth.
pub struct Client {
    pub(super) agent: ureq::Agent,
    pub(super) token: Option<String>,
}

impl Client {
    pub fn new() -> Result<Self, String> {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .user_agent(concat!("xfetch/", env!("CARGO_PKG_VERSION")))
            .max_redirects(5)
            .http_status_as_error(false)
            .build()
            .into();
        let token = std::env::var("GH_TOKEN")
            .or_else(|_| std::env::var("GITHUB_TOKEN"))
            .ok()
            .filter(|value| !value.trim().is_empty());
        Ok(Self { agent, token })
    }

    /// Fetches a small JSON/text document with a bounded size.
    pub fn get_text(&self, url: &str, cap: usize, timeout: Duration) -> Result<String, String> {
        let mut response = self.request(url, timeout)?;
        let mut body = Vec::new();
        response
            .body
            .with_config()
            .limit(cap as u64 + 1)
            .reader()
            .take(cap as u64 + 1)
            .read_to_end(&mut body)
            .map_err(|err| format!("Failed to read '{}': {}", url, err))?;
        if body.len() > cap {
            return Err(format!("Response from '{}' is too large", url));
        }
        String::from_utf8(body).map_err(|_| format!("Response from '{}' is not UTF-8", url))
    }

    /// Downloads a binary asset with a bounded size.
    pub fn get_bytes(&self, url: &str, cap: usize) -> Result<Vec<u8>, String> {
        let mut response = self.request(url, Duration::from_secs(300))?;
        let declared = response.content_length.unwrap_or(0);
        if declared > cap as u64 {
            return Err(format!(
                "Asset from '{}' is larger than the {} MiB limit",
                url,
                cap / (1024 * 1024)
            ));
        }

        let mut body = Vec::new();
        response
            .body
            .with_config()
            .limit(cap as u64 + 1)
            .reader()
            .take(cap as u64 + 1)
            .read_to_end(&mut body)
            .map_err(|err| format!("Failed to download '{}': {}", url, err))?;
        if body.len() > cap {
            return Err(format!("Asset from '{}' exceeds the size limit", url));
        }
        Ok(body)
    }
}
