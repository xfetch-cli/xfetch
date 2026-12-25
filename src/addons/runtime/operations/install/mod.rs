//! Artifact installation operations routed to runtime providers.

mod download;
mod file;
mod source;

pub use download::download_install;
pub use file::install_file;
pub use source::install_source;
