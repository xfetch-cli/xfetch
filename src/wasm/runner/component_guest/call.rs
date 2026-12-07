//! Component instantiation and invocation of the guest `run` export.

use super::super::{GuestKind, map_execution_error};
use super::bindings;
use super::io::{forward_stderr, request_json};
use super::state::ComponentState;
use super::wasi::build_wasi;
use crate::wasm::engine;
use crate::wasm::host::HostContext;
use crate::wasm::manifest::Manifest;
use std::time::Instant;
use wasmtime::component::{Component, HasSelf, Linker};
use wasmtime::{Store, StoreLimitsBuilder};
use wasmtime_wasi::p2::pipe::MemoryOutputPipe;

/// Cap for guest stderr forwarded to the terminal.
const STDERR_CAP: usize = 256 * 1024;

/// Runs a component and returns its JSON response bytes.
pub(crate) fn run(
    bytes: &[u8],
    manifest: &Manifest,
    ctx: HostContext,
    request: &[u8],
    kind: GuestKind,
) -> Result<Vec<u8>, String> {
    let engine = engine::engine();
    let component = Component::new(engine, bytes)
        .map_err(|err| format!("Failed to compile component '{}': {}", ctx.name, err))?;

    let stdout = MemoryOutputPipe::new(manifest.limits.output_bytes().max(1));
    let stderr = MemoryOutputPipe::new(STDERR_CAP);
    let wasi = build_wasi(&ctx, request, stdout.clone(), stderr.clone())?;

    let timeout = ctx.deadline.saturating_duration_since(Instant::now());
    let deadline = ctx.deadline;
    let name = ctx.name.clone();

    let limits = StoreLimitsBuilder::new()
        .memory_size(manifest.limits.memory_bytes().max(1))
        .build();
    let mut store = Store::new(
        engine,
        ComponentState {
            wasi,
            table: wasmtime_wasi::ResourceTable::new(),
            limits,
            host: ctx,
        },
    );
    store.limiter(|state| &mut state.limits);
    store.set_epoch_deadline(engine::deadline_ticks(timeout));
    store.epoch_deadline_trap();

    let mut linker: Linker<ComponentState> = Linker::new(engine);
    wasmtime_wasi::p2::add_to_linker_sync(&mut linker)
        .map_err(|err| format!("Failed to configure WASI for '{}': {}", name, err))?;

    let response = match kind {
        GuestKind::Plugin => {
            bindings::plugin::xfetch::runtime::host::add_to_linker::<
                ComponentState,
                HasSelf<ComponentState>,
            >(&mut linker, |state| state)
            .map_err(|err| format!("Failed to configure host for '{}': {}", name, err))?;
            let pre = linker
                .instantiate_pre(&component)
                .map_err(|err| format!("Failed to prepare '{}': {}", name, err))?;
            let guest = bindings::plugin::PluginPre::new(pre)
                .map_err(|err| format!("Invalid plugin world for '{}': {}", name, err))?
                .instantiate(&mut store)
                .map_err(|err| format!("Failed to instantiate '{}': {}", name, err))?;
            call_guest(
                &name,
                deadline,
                timeout,
                guest.call_run(&mut store, request_json(request)),
            )
        }
        GuestKind::Effect => {
            bindings::effect::xfetch::runtime::host::add_to_linker::<
                ComponentState,
                HasSelf<ComponentState>,
            >(&mut linker, |state| state)
            .map_err(|err| format!("Failed to configure host for '{}': {}", name, err))?;
            let pre = linker
                .instantiate_pre(&component)
                .map_err(|err| format!("Failed to prepare '{}': {}", name, err))?;
            let guest = bindings::effect::EffectPre::new(pre)
                .map_err(|err| format!("Invalid effect world for '{}': {}", name, err))?
                .instantiate(&mut store)
                .map_err(|err| format!("Failed to instantiate '{}': {}", name, err))?;
            call_guest(
                &name,
                deadline,
                timeout,
                guest.call_run(&mut store, request_json(request)),
            )
        }
        GuestKind::Extension => {
            bindings::extension::xfetch::runtime::host::add_to_linker::<
                ComponentState,
                HasSelf<ComponentState>,
            >(&mut linker, |state| state)
            .map_err(|err| format!("Failed to configure host for '{}': {}", name, err))?;
            let pre = linker
                .instantiate_pre(&component)
                .map_err(|err| format!("Failed to prepare '{}': {}", name, err))?;
            let guest = bindings::extension::ExtensionPre::new(pre)
                .map_err(|err| format!("Invalid extension world for '{}': {}", name, err))?
                .instantiate(&mut store)
                .map_err(|err| format!("Failed to instantiate '{}': {}", name, err))?;
            call_guest(
                &name,
                deadline,
                timeout,
                guest.call_run(&mut store, request_json(request)),
            )
        }
        GuestKind::Command => {
            bindings::command::xfetch::runtime::host::add_to_linker::<
                ComponentState,
                HasSelf<ComponentState>,
            >(&mut linker, |state| state)
            .map_err(|err| format!("Failed to configure host for '{}': {}", name, err))?;
            let pre = linker
                .instantiate_pre(&component)
                .map_err(|err| format!("Failed to prepare '{}': {}", name, err))?;
            let guest = bindings::command::CommandPre::new(pre)
                .map_err(|err| format!("Invalid command world for '{}': {}", name, err))?
                .instantiate(&mut store)
                .map_err(|err| format!("Failed to instantiate '{}': {}", name, err))?;
            call_guest(
                &name,
                deadline,
                timeout,
                guest.call_run(&mut store, request_json(request)),
            )
        }
        GuestKind::Layer => {
            bindings::layer::xfetch::runtime::host::add_to_linker::<
                ComponentState,
                HasSelf<ComponentState>,
            >(&mut linker, |state| state)
            .map_err(|err| format!("Failed to configure host for '{}': {}", name, err))?;
            let pre = linker
                .instantiate_pre(&component)
                .map_err(|err| format!("Failed to prepare '{}': {}", name, err))?;
            let guest = bindings::layer::LayerPre::new(pre)
                .map_err(|err| format!("Invalid layer world for '{}': {}", name, err))?
                .instantiate(&mut store)
                .map_err(|err| format!("Failed to instantiate '{}': {}", name, err))?;
            call_guest(
                &name,
                deadline,
                timeout,
                guest.call_run(&mut store, request_json(request)),
            )
        }
    };

    forward_stderr(&stderr);
    response
}

/// Normalizes the three generated `call_run` results (same shape, distinct
/// types) into the output contract.
fn call_guest(
    name: &str,
    deadline: Instant,
    timeout: std::time::Duration,
    result: wasmtime::Result<Result<String, String>>,
) -> Result<Vec<u8>, String> {
    match result {
        Ok(Ok(body)) => {
            if body.is_empty() {
                Err(format!("Wasm guest '{}' produced no output", name))
            } else {
                Ok(body.into_bytes())
            }
        }
        Ok(Err(guest_error)) => Err(format!(
            "Wasm guest '{}' returned an error: {}",
            name, guest_error
        )),
        Err(trap) => match super::super::exit_code(&trap) {
            Some(0) => Err(format!(
                "Wasm guest '{}' exited before returning a response",
                name
            )),
            Some(code) => Err(format!("Wasm guest '{}' exited with code {}", name, code)),
            None => Err(map_execution_error(name, deadline, timeout, trap)),
        },
    }
}
