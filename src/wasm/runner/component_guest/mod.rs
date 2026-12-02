//! Component-model runner for typed guests.
//!
//! Components implement one of the worlds in `wit/xfetch-runtime.wit`
//! (`plugin`, `effect`, `extension` or `command`). The world's `run` export
//! receives the JSON request string and returns the response string (JSON for
//! plugins/effects/extensions, plain text for commands); host
//! capabilities arrive as typed WIT imports instead of the JSON bridge used by
//! core modules. WASI preview 2 is linked as well, so componentized Python,
//! JavaScript and `wit-bindgen` guests get clocks, random and preopened
//! filesystems for free.

pub mod bindings;
mod call;
mod io;
mod state;
mod wasi;

pub(super) use call::run;
