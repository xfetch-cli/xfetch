mod constants;
mod entries;
mod entry;
mod lock;
mod paths;
mod store;
mod time;

#[cfg(test)]
mod tests;

pub use store::{clean, get, set};

#[cfg(test)]
use constants::MAX_VALUE_BYTES;
#[cfg(test)]
use std::time::Duration;
