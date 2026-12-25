//! Remote addon catalogs used by `search` and `available`.
//!
//! Each addon repository publishes an `index.json` at its root. The catalog is
//! intentionally small: it only carries the metadata needed to discover an
//! addon before installing it. Installation still uses the repository and
//! manifest, so the catalog cannot grant capabilities by itself.

mod document;
mod entry;
mod layer;
mod query;
mod render;
mod source;

#[cfg(test)]
mod tests;

#[allow(unused_imports)]
pub use document::{Catalog, CatalogRoute};
pub use entry::CatalogEntry;
#[allow(unused_imports)]
pub use query::{all, find, search};
pub use render::print_search;
