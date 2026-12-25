/// GitHub API endpoint used to discover the latest release. Overridable for
/// mirrors and tests with `XFETCH_UPDATE_API`.
const DEFAULT_UPDATE_API: &str = "https://api.github.com/repos/xfetch-cli/xfetch/releases/latest";

/// The API base, honoring the mirror override.
pub(crate) fn api_base() -> String {
    std::env::var("XFETCH_UPDATE_API").unwrap_or_else(|_| DEFAULT_UPDATE_API.to_string())
}
