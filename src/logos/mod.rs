//! Distro logo resolution for `--gen-config`.
//!
//! Fetches the ASCII art of the detected OS/distro from the `xfetch-cli/logos`
//! catalog (index + raw files over HTTPS, via the shared ureq client).
//! Everything here is best-effort: on any failure (no network, bad catalog,
//! invalid art) the caller falls back to the default behavior.
//!
//! OS detection is delegated to `crate::info::platform` (one folder per OS),
//! so this module has no `#[cfg(target_os)]` blocks of its own.

mod constants;
mod distro;
mod fetch;
mod model;
mod validate;

#[cfg(test)]
mod tests;

pub use distro::fetch_distro_logo;
pub use fetch::{fetch_art, fetch_index};
pub use model::{LogoEntry, find_entry};
#[allow(unused_imports)]
pub use model::{LogoIndex, resolve_entry};

#[cfg(test)]
use constants::{MAX_ART_SIZE, MAX_LINE_WIDTH};
#[cfg(test)]
use validate::validate_art;
