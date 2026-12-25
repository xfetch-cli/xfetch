//! Windows prebuilt archive extraction and in-place replacement.

mod archive;
mod replace;

pub(super) use archive::extract_binary;
pub(super) use replace::replace_binary;

#[cfg(test)]
mod tests;
