use crate::config::Config;
use crate::info::Info;

#[cfg(not(any(unix, windows)))]
pub fn draw_daemon(_info: &Info, _config: &Config) {
    eprintln!("Daemon mode is not supported on this platform.");
}

#[cfg(not(any(unix, windows)))]
pub fn stop_daemon() -> bool {
    eprintln!("Daemon mode is not supported on this platform.");
    false
}

#[cfg(not(any(unix, windows)))]
pub fn draw_live_daemon(
    _info: &Info,
    _config: &Config,
    _config_path: Option<String>,
    _reload: bool,
) {
    eprintln!("Live daemon mode is not supported on this platform.");
}

#[cfg(not(any(unix, windows)))]
pub fn stop_live_daemon() -> bool {
    eprintln!("Live daemon mode is not supported on this platform.");
    false
}
