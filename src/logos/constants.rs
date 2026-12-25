use std::time::Duration;

pub(super) const LOGOS_BASE_URL: &str = "https://raw.githubusercontent.com/xfetch-cli/logos/main";
/// Env override for testing against local mirrors/fork branches
/// (e.g. `XFETCH_LOGOS_URL=http://localhost:8000`).
pub(super) const LOGOS_URL_ENV: &str = "XFETCH_LOGOS_URL";
pub(super) const FETCH_TIMEOUT: Duration = Duration::from_secs(10);
pub(super) const MAX_ART_SIZE: usize = 64 * 1024;
pub(super) const MAX_FETCH_BYTES: u64 = 1024 * 1024;
pub(super) const MAX_LINE_WIDTH: usize = 200;
