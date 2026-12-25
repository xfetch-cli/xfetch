//! JSON stdio protocol between the core and external runtime providers.
//!
//! Request:  `{"protocol":"xfetch-runtime/1","operation":"<op>","args":{...}}`
//! Response: `{"protocol":"xfetch-runtime/1","ok":true,"result":<value>}`
//!        or `{"protocol":"xfetch-runtime/1","ok":false,"error":"<message>"}`

mod codec;
mod invoke;

pub(super) use codec::{decode_base64, encode_base64};
pub(super) use invoke::{invoke, missing_layer_error};
