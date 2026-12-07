//! Generated bindings, one module per world, and their typed host interface.
//!
//! Each world imports the same host interface but generates nominally distinct
//! types, so the host side uses a macro to implement all of them.

use crate::wasm::host::{self, HostCallError, HostErrorKind};
use serde_json::{Value, json};

use super::io::{bytes_from_field, headers_from_value};
use super::state::ComponentState;

pub mod plugin {
    wasmtime::component::bindgen!({ path: "wit/xfetch-runtime.wit", world: "plugin" });
}
pub mod effect {
    wasmtime::component::bindgen!({ path: "wit/xfetch-runtime.wit", world: "effect" });
}
pub mod extension {
    wasmtime::component::bindgen!({ path: "wit/xfetch-runtime.wit", world: "extension" });
}
pub mod command {
    wasmtime::component::bindgen!({ path: "wit/xfetch-runtime.wit", world: "command" });
}
pub mod layer {
    wasmtime::component::bindgen!({ path: "wit/xfetch-runtime.wit", world: "layer" });
}

/// Implements the generated `host` interface for one world.
///
/// `$convert` names the per-world error converter to avoid collisions between
/// the three expanded impl blocks.
macro_rules! impl_host_interface {
    ($world:ident, $convert:ident) => {
        impl self::$world::xfetch::runtime::host::Host for ComponentState {
            fn fetch(
                &mut self,
                req: self::$world::xfetch::runtime::types::HttpRequest,
            ) -> Result<
                self::$world::xfetch::runtime::types::HttpResponse,
                self::$world::xfetch::runtime::types::HostError,
            > {
                let mut headers = Vec::new();
                for (name, value) in &req.headers {
                    headers.push(json!([name, value]));
                }

                let args = json!({
                    "method": req.method,
                    "url": req.url,
                    "headers": headers,
                    "body_base64": req.body.as_ref().map(|body| host::to_base64(body)),
                    "timeout_ms": req.timeout_ms,
                });

                let value =
                    host::dispatch_value("http", &args, &self.host).map_err(Self::$convert)?;

                Ok(self::$world::xfetch::runtime::types::HttpResponse {
                    status: value["status"].as_u64().unwrap_or(0) as u16,
                    headers: headers_from_value(&value),
                    body: bytes_from_field(&value, "body_base64"),
                })
            }

            fn exec(
                &mut self,
                req: self::$world::xfetch::runtime::types::ExecRequest,
            ) -> Result<
                self::$world::xfetch::runtime::types::ExecResult,
                self::$world::xfetch::runtime::types::HostError,
            > {
                let mut env = serde_json::Map::new();
                for (name, value) in &req.env {
                    env.insert(name.clone(), Value::String(value.clone()));
                }

                let args = json!({
                    "program": req.program,
                    "args": req.args,
                    "stdin_base64": req.stdin.as_ref().map(|stdin| host::to_base64(stdin)),
                    "env": env,
                    "timeout_ms": req.timeout_ms,
                });

                let value =
                    host::dispatch_value("exec", &args, &self.host).map_err(Self::$convert)?;

                Ok(self::$world::xfetch::runtime::types::ExecResult {
                    code: value["code"].as_i64().unwrap_or(-1) as i32,
                    stdout: bytes_from_field(&value, "stdout_base64"),
                    stderr: bytes_from_field(&value, "stderr_base64"),
                })
            }

            fn log(&mut self, level: String, message: String) {
                host::log_message(&self.host.name, &level, &message);
            }

            fn protocol_version(&mut self) -> u32 {
                host::PROTOCOL_VERSION
            }
        }

        impl ComponentState {
            /// Maps a host-call failure into the world's generated error type.
            #[allow(dead_code)]
            fn $convert(err: HostCallError) -> self::$world::xfetch::runtime::types::HostError {
                use self::$world::xfetch::runtime::types::HostError as Generated;
                match err.kind {
                    HostErrorKind::Denied => Generated::Denied(err.message),
                    HostErrorKind::Failed => Generated::Failed(err.message),
                    HostErrorKind::Timeout => Generated::Timeout(err.message),
                    HostErrorKind::TooLarge => Generated::TooLarge(err.message),
                    HostErrorKind::Unsupported => Generated::Unsupported(err.message),
                }
            }
        }
    };
}

impl_host_interface!(plugin, to_host_error_plugin);
impl_host_interface!(effect, to_host_error_effect);
impl_host_interface!(extension, to_host_error_extension);
impl_host_interface!(command, to_host_error_command);
impl_host_interface!(layer, to_host_error_layer);
