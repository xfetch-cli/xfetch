//! Shared GPU field extraction: the *rules* used by every platform's
//! `gpu_fields` to split a raw GPU line into structured fields. Each OS
//! folder keeps its own extractor (it knows the shape of its probe output);
//! the shared pieces avoid duplicating vendor/VRAM heuristics.

mod detect;
mod fields;
mod naming;

pub use detect::detect_vendor;
#[allow(unused_imports)]
pub use fields::{bracket_content, fields_from_name};
pub use naming::{model_from_name, trailing_vram};

#[cfg(test)]
mod tests;
