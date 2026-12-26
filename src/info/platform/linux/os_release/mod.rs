//! `/etc/os-release` parsing used by the logo catalog resolution
//! (`crate::logos`), Linux-only.

mod parse;

pub use parse::detect_os_ids;
#[cfg(test)]
pub use parse::parse_os_release;

#[cfg(test)]
mod tests;
