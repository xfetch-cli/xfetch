//! WASI preview 2 context construction for component guests.

use crate::wasm::host::HostContext;
use crate::wasm::manifest::FsMode;
use crate::wasm::policy::FsMount;
use wasmtime_wasi::p2::pipe::{MemoryInputPipe, MemoryOutputPipe};
use wasmtime_wasi::{FsPerms, WasiCtx, WasiCtxBuilder};

/// Builds the preview2 context shared with the component.
pub(super) fn build_wasi(
    ctx: &HostContext,
    request: &[u8],
    stdout: MemoryOutputPipe,
    stderr: MemoryOutputPipe,
) -> Result<WasiCtx, String> {
    let mut builder = WasiCtxBuilder::new();
    builder.stdin(MemoryInputPipe::new(request.to_vec()));
    builder.stdout(stdout);
    builder.stderr(stderr);
    // `argv` stays empty unless the manifest grants the `args` capability.
    if ctx.policy.args {
        builder.args(&[ctx.name.as_str()]);
    }

    for (name, value) in std::env::vars().filter(|(name, _)| ctx.policy.env_allowed(name)) {
        builder.env(name, value);
    }

    for mount in ctx.policy.fs_mounts() {
        builder
            .preopened_dir(&mount.host, &mount.guest, mount_perms(mount))
            .map_err(|err| {
                format!(
                    "Failed to mount '{}' for '{}': {}",
                    mount.host.display(),
                    ctx.name,
                    err
                )
            })?;
    }

    Ok(builder.build())
}

/// Maps a manifest mount mode to WASI permissions.
fn mount_perms(mount: &FsMount) -> FsPerms {
    match mount.mode {
        FsMode::Ro => FsPerms::ReadOnly,
        FsMode::Rw => FsPerms::ReadWrite,
    }
}
