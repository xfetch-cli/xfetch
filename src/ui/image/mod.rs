//! Native image printing for terminals that expose the Kitty graphics
//! protocol through the environment.
//!
//! `viuer` detects support by writing a DA1 query and reading the terminal's
//! reply from stdin with `console::Term::read_key`, which briefly restores the
//! tty between every byte. A reply that lands in that window is echoed by the
//! line discipline (`^[[?62;52;c`), and the probe can block or swallow typed
//! input. When Kitty is identified up front we can send the graphics escape
//! directly instead: no capability query, no stdin read and no DSR wait.
//!
//! Pixels can travel inline (base64 in the graphics escape, the default) or
//! through a per-render temporary file that Kitty reads and deletes. The file
//! transport is opt-in (`logo_kitty_transfer: "file"`) and falls back to
//! inline whenever the file cannot be created or written.

mod kitty;
mod transfer;

#[cfg(test)]
use base64::Engine as _;

#[allow(unused_imports)]
pub(crate) use kitty::{cells_for, kitty_sequences};
pub(crate) use kitty::{direct_kitty_available, print_kitty};
pub(crate) use transfer::KittyTransfer;

#[cfg(test)]
pub(crate) use kitty::CHUNK_LEN;
#[cfg(test)]
use std::fs;
#[cfg(test)]
use std::path::Path;
#[cfg(test)]
pub(crate) use transfer::{
    kitty_file_sequence, temp_file_name, write_file_transfer_in, write_temp_rgba_in,
};

#[cfg(test)]
mod tests;
