//! In-place prebuilt updates.
//!
//! The release asset is downloaded, verified against the published
//! `SHA256SUMS`, extracted to a hidden temporary file next to the target and
//! moved over the current executable. The previous binary is kept once as
//! `xfetch.bak` / `xfetch.exe.bak` (overwritten by the next update, so no
//! version graveyard accumulates).
//!
//! Unix uses an atomic rename. Windows cannot delete a running executable, so
//! the replacement is delegated to `self-replace`, which renames the running
//! image aside and moves the new one into place.

mod dispatch;
#[cfg(unix)]
mod unix;
mod update;
#[cfg(windows)]
mod windows;

#[allow(unused_imports)]
pub(super) use self::update::MAX_ASSET;
pub use self::update::update_prebuilt;

#[cfg(test)]
mod tests;
