//! Process-tree handling on Windows.
//!
//! `std::process::Child::kill()` performs a plain `TerminateProcess` on the
//! direct child only. Windows tools used by the probes (winget's COM server,
//! PowerShell helpers) can spawn grandchildren that survive that kill and
//! keep inherited handles (e.g. our stdout pipe) open, which would block the
//! pipe readers forever. `taskkill /T` walks and terminates the whole
//! descendant tree.

mod tree;

pub use tree::kill_process_tree;
