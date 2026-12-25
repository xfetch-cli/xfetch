//! Live stats daemon (`daemon_live` in config).
//!
//! Sibling of `ui/daemon.rs` (the animated-logo daemon), kept in its own file
//! so the existing daemon stays untouched. It pins a fetch block at the top of
//! the terminal and re-probes a lightweight subset of modules every
//! `daemon_live_refresh` seconds, re-rendering the block with fresh values
//! (cpu/memory/battery/...). When `logo_animation` is configured, the logo
//! keeps animating while the content updates live; otherwise the logo is
//! static.
//!
//! With `daemon_live_reload` (or `--daemon-live-reload`) the block also
//! watches the config file (and the active theme) and re-applies changes —
//! modules, colors, layout, logo, refresh cadence — without restarting.
//!
//! The engine is platform-agnostic: it reuses the probes from
//! `info::platform` and the per-OS refresh cadence/module policy from
//! `platform/<os>/live.rs`.

mod r#loop;
mod process;
mod render;
mod run;
mod signal;
mod state;

#[cfg(test)]
pub(crate) use crate::config::ModuleConfig;
#[cfg(test)]
pub(crate) use crate::info::platform::LivePolicy;
#[cfg(test)]
pub(crate) use state::{ReloadWatch, live_config, live_modules};

#[cfg(test)]
use crate::config::Config;
pub use process::stop_live_daemon;
pub use run::draw_live_daemon;
pub use signal::INTERRUPTED;
#[cfg(test)]
use state::LiveBlock;
#[cfg(test)]
use std::path::PathBuf;
#[cfg(test)]
use std::time::Duration;

#[cfg(test)]
mod tests;
