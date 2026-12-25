use super::core::Client;
use std::time::Duration;

pub(super) struct HttpResponse {
    pub(super) content_length: Option<u64>,
    pub(super) body: ureq::Body,
}

impl Client {
    /// Sends a GET with the standard headers.
    pub(super) fn request(&self, url: &str, timeout: Duration) -> Result<HttpResponse, String> {
        let mut request = self
            .agent
            .get(url)
            .config()
            .timeout_global(Some(timeout))
            .build()
            .header("Accept", "application/vnd.github+json");
        if let Some(token) = &self.token {
            request = request.header("Authorization", format!("Bearer {}", token));
        }

        let mut response = request
            .call()
            .map_err(|err| format!("Request to '{}' failed: {}", url, err))?;
        let status = response.status().as_u16();
        if !(200..300).contains(&status) {
            if status == 403 {
                return Err(format!(
                    "'{}' returned HTTP 403 (rate limit?). Set GH_TOKEN or try again later.",
                    url
                ));
            }
            let body = response
                .body_mut()
                .with_config()
                .limit(160)
                .read_to_string()
                .unwrap_or_default();
            return Err(format!("'{}' returned HTTP {}: {}", url, status, body));
        }

        let content_length = response
            .headers()
            .get("content-length")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.parse::<u64>().ok());
        Ok(HttpResponse {
            content_length,
            body: response.into_body(),
        })
    }
}
