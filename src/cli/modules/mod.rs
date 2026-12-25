mod catalog;
mod entries;
mod find;
mod model;
mod print;

pub use catalog::MODULES;
#[allow(unused_imports)]
pub use find::{find, is_known};
pub use model::ModuleInfo;
pub use print::print_modules;

#[cfg(test)]
mod tests;
