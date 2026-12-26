#[cfg(target_os = "linux")]
mod linux;
#[cfg(not(any(windows, target_os = "linux")))]
mod other;
#[cfg(any(windows, target_os = "linux"))]
mod strip;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub(super) use linux::{strip_target_suffix, strip_url_target_suffix};
#[cfg(not(any(windows, target_os = "linux")))]
pub(super) use other::{strip_target_suffix, strip_url_target_suffix};
#[cfg(windows)]
pub(super) use windows::{strip_target_suffix, strip_url_target_suffix};
