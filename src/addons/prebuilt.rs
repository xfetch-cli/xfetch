//! Prebuilt addon resolution and installation.
//!
//! Remote name installs and `install --all` prefer published artifacts so a
//! fresh machine does not need `git` or a Rust toolchain:
//!
//! - wasm addons advertise `artifact_url` + `sha256` in their
//!   `xfetch-<label>.json` manifest;
//! - native addons advertise one URL + digest per target in
//!   `xfetch-artifacts.json`.
//!
//! Both files are read from the repository's raw URL derived from the catalog
//! entry. When neither exists (custom repositories, unsupported platform) the
//! caller can fall back to a source build.

use crate::addons::catalog::{self, CatalogEntry};
use crate::addons::model::AddonKind;
use crate::addons::report::{InstallReport, SkippedAddon};
use crate::hash::{normalize_sha256, verify_sha256};
use crate::wasm::manifest::{MANIFEST_VERSION, Manifest};
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fs;
use std::time::Duration;

const MANIFEST_LIMIT: u64 = 256 * 1024;
const ARTIFACT_LIMIT: u64 = 64 * 1024 * 1024;
const MANIFEST_TIMEOUT_SECS: u64 = 15;
const ARTIFACT_TIMEOUT_SECS: u64 = 120;

/// A resolved prebuilt artifact ready to download.
#[derive(Debug, Clone)]
pub enum PrebuiltArtifact {
    /// Portable wasm guest plus the sidecar manifest.
    Wasm {
        url: String,
        sha256: String,
        manifest: Box<Manifest>,
    },
    /// Native executable for the current target.
    Native {
        url: String,
        sha256: String,
        target: String,
    },
}

impl PrebuiltArtifact {
    pub const fn runtime(&self) -> &'static str {
        match self {
            Self::Wasm { .. } => "wasm",
            Self::Native { .. } => "native",
        }
    }
}

/// One target's native artifact as published by the addon repository.
#[derive(Debug, Clone, Deserialize)]
struct NativeArtifact {
    url: String,
    sha256: String,
}

/// `xfetch-artifacts.json` document.
#[derive(Debug, Clone, Deserialize)]
struct NativeArtifacts {
    #[serde(default = "default_schema_version")]
    schema_version: u32,
    #[serde(default)]
    artifacts: BTreeMap<String, NativeArtifact>,
}

fn default_schema_version() -> u32 {
    1
}

/// Resolves the prebuilt artifact advertised for `entry`, if any.
///
/// Returns `Ok(None)` when the repository simply does not publish an artifact
/// for this addon/platform. Invalid or unsafe metadata is an error.
pub fn resolve(kind: AddonKind, entry: &CatalogEntry) -> Result<Option<PrebuiltArtifact>, String> {
    let Some(path) = entry.path.as_deref().filter(|path| !path.trim().is_empty()) else {
        return Ok(None);
    };
    let Some(repo) = entry.repo.clone().or_else(|| default_repo(kind)) else {
        return Ok(None);
    };
    let reference = entry.reference.as_deref().unwrap_or("main");
    let Some(base) = raw_base(&repo, reference) else {
        return Ok(None);
    };
    let path = safe_repo_path(path)?;
    let label = kind.label();
    let runtime = entry.runtime.as_deref();

    if !matches!(runtime, Some("native")) {
        let url = repo_file_url(&base, &path, &format!("xfetch-{}.json", label));
        if let Some(manifest) = fetch_manifest(&url)? {
            if !manifest_matches(kind, &manifest) {
                return Err(format!(
                    "Manifest '{}' is not a {} manifest",
                    url,
                    kind.label()
                ));
            }
            if let Some(artifact_url) = manifest.artifact_url.as_deref() {
                let Some(sha256) = manifest.sha256.as_deref() else {
                    return Err(format!(
                        "Manifest '{}' advertises an artifact without a SHA-256 checksum",
                        url
                    ));
                };
                let sha256 = normalize_sha256(sha256)?;
                crate::net::require_secure_url(artifact_url)?;
                return Ok(Some(PrebuiltArtifact::Wasm {
                    url: artifact_url.to_string(),
                    sha256,
                    manifest: Box::new(manifest),
                }));
            }
        }
    }

    if matches!(runtime, Some("native")) || runtime.is_none() {
        let url = repo_file_url(&base, &path, "xfetch-artifacts.json");
        if let Some(artifacts) = fetch_artifacts(&url)? {
            if artifacts.schema_version != 1 {
                return Err(format!(
                    "Unsupported artifact index schema version {} in '{}'",
                    artifacts.schema_version, url
                ));
            }
            for target in host_target_keys() {
                if let Some(artifact) = artifacts.artifacts.get(&target) {
                    let sha256 = normalize_sha256(&artifact.sha256)?;
                    crate::net::require_secure_url(&artifact.url)?;
                    return Ok(Some(PrebuiltArtifact::Native {
                        url: artifact.url.clone(),
                        sha256,
                        target,
                    }));
                }
            }
        }
    }

    Ok(None)
}

/// Downloads and installs `artifact`, then records the install receipt.
///
/// `sha256_override` is the `--sha256` CLI value and takes precedence over the
/// digest published with the artifact.
pub fn install(
    kind: AddonKind,
    name: &str,
    entry: &CatalogEntry,
    artifact: &PrebuiltArtifact,
    sha256_override: Option<&str>,
) -> Result<(), String> {
    install_artifact(kind, name, artifact, sha256_override)?;
    if let Err(err) = crate::addons::receipt::record(
        kind,
        name,
        crate::addons::receipt::RecordInfo {
            source: "catalog",
            repo: entry.repo.as_deref(),
            source_path: entry.path.as_deref(),
            reference: None,
            catalog: Some(entry),
            method: crate::addons::receipt::InstallMethod::Prebuilt,
        },
    ) {
        crate::runtime::warn(format!(
            "Installed {} '{}' but the install receipt could not be written: {}",
            kind.label(),
            name,
            err
        ));
    }
    Ok(())
}

/// Downloads and installs `artifact` without writing the install receipt.
///
/// Used by `update`, which records the receipt itself so it can preserve the
/// original install origin and roll back on a receipt failure.
pub(crate) fn install_artifact(
    kind: AddonKind,
    name: &str,
    artifact: &PrebuiltArtifact,
    sha256_override: Option<&str>,
) -> Result<(), String> {
    crate::install_support::validate_guest_name(name)?;
    match artifact {
        PrebuiltArtifact::Wasm {
            url,
            sha256,
            manifest,
        } => {
            let expected = expected_sha(sha256_override, sha256)?;
            crate::wasm::install::download_and_install(
                url,
                Some((**manifest).clone()),
                Some(&expected),
                &kind.directory(),
                kind.prefix(),
                name,
                kind.label(),
            )?;
            kind.remove_native_artifact(name);
        }
        PrebuiltArtifact::Native {
            url,
            sha256,
            target,
        } => {
            let expected = expected_sha(sha256_override, sha256)?;
            install_native(kind, name, url, &expected, target, &kind.directory())?;
            kind.remove_wasm_artifact(name);
        }
    }
    Ok(())
}

/// Maximum concurrent prebuilt addon downloads during `install --all`.
const PREBUILT_JOB_LIMIT: usize = 8;

#[derive(Debug)]
enum JobOutcome {
    Installed,
    AlreadyInstalled,
    NoArtifact,
    Failed(String),
}

#[derive(Debug)]
struct JobResult {
    outcome: JobOutcome,
    logs: Vec<crate::runtime::CapturedOutput>,
}

/// Installs every catalog addon from its prebuilt artifact.
///
/// Addons that already exist are skipped unless `force` is set. Addons without
/// an artifact for this platform are reported instead of falling back to a
/// source build, so `--all` never invokes a compiler.
///
/// Jobs run concurrently with a bounded worker pool. Each job captures its
/// output per thread; once every job finishes, output is replayed in catalog
/// order so the terminal stays sequential and deterministic. A failing job
/// never cancels the others, and transient failures get one retry at the end.
pub fn install_all(
    kind: AddonKind,
    force: bool,
    sequential: bool,
) -> Result<InstallReport, String> {
    let entries = catalog::all(kind)?;
    let mut results: Vec<Option<JobResult>> = entries.iter().map(|_| None).collect();
    let mut pending = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for (index, entry) in entries.iter().enumerate() {
        let name = entry.install_name().to_string();
        if let Err(err) = crate::install_support::validate_guest_name(&name) {
            results[index] = Some(JobResult {
                outcome: JobOutcome::Failed(format!("invalid addon name: {}", err)),
                logs: Vec::new(),
            });
            continue;
        }
        if !seen.insert(name.clone()) {
            results[index] = Some(JobResult {
                outcome: JobOutcome::Failed(format!("duplicate addon name '{}' in catalog", name)),
                logs: Vec::new(),
            });
            continue;
        }
        if !force && kind.installed_path(&name).is_some() {
            results[index] = Some(JobResult {
                outcome: JobOutcome::AlreadyInstalled,
                logs: Vec::new(),
            });
            continue;
        }
        pending.push(index);
    }

    if sequential {
        run_prebuilt_sequential(kind, &entries, &mut results, &pending);
        let retry: Vec<usize> = pending
            .iter()
            .copied()
            .filter(|index| {
                matches!(
                    results[*index].as_ref().map(|result| &result.outcome),
                    Some(JobOutcome::Failed(err)) if is_transient_error(err)
                )
            })
            .collect();
        if !retry.is_empty() {
            run_prebuilt_sequential(kind, &entries, &mut results, &retry);
        }
    } else {
        let workers = prebuilt_worker_limit();
        run_prebuilt_wave(kind, &entries, &mut results, &pending, workers);

        let retry: Vec<usize> = pending
            .iter()
            .copied()
            .filter(|index| {
                matches!(
                    results[*index].as_ref().map(|result| &result.outcome),
                    Some(JobOutcome::Failed(err)) if is_transient_error(err)
                )
            })
            .collect();
        if !retry.is_empty() {
            run_prebuilt_wave(
                kind,
                &entries,
                &mut results,
                &retry,
                workers.min(retry.len()),
            );
        }
    }

    let mut report = InstallReport::default();
    for (index, entry) in entries.iter().enumerate() {
        let Some(result) = results[index].take() else {
            continue;
        };
        crate::runtime::replay_output(&result.logs);
        let name = entry.install_name().to_string();
        match result.outcome {
            JobOutcome::Installed => report.installed.push(name),
            JobOutcome::AlreadyInstalled => {
                report.skipped.push(SkippedAddon::already_installed(name))
            }
            JobOutcome::NoArtifact => report.skipped.push(SkippedAddon::new(
                name,
                "no prebuilt artifact is published for this platform",
            )),
            JobOutcome::Failed(err) => report.skipped.push(SkippedAddon::new(name, err)),
        }
    }

    Ok(report)
}

fn prebuilt_worker_limit() -> usize {
    std::thread::available_parallelism()
        .map(|count| count.get())
        .unwrap_or(4)
        .clamp(2, PREBUILT_JOB_LIMIT)
}

fn run_prebuilt_sequential(
    kind: AddonKind,
    entries: &[CatalogEntry],
    results: &mut [Option<JobResult>],
    indices: &[usize],
) {
    for &index in indices {
        let outcome = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            install_prebuilt_entry(kind, &entries[index])
        })) {
            Ok(outcome) => outcome,
            Err(_) => {
                JobOutcome::Failed("internal panic while installing prebuilt addon".to_string())
            }
        };
        let result = JobResult {
            outcome,
            logs: Vec::new(),
        };
        match results[index].as_mut() {
            Some(existing) => {
                existing.logs.extend(result.logs);
                existing.outcome = result.outcome;
            }
            None => results[index] = Some(result),
        }
    }
}

fn run_prebuilt_wave(
    kind: AddonKind,
    entries: &[CatalogEntry],
    results: &mut [Option<JobResult>],
    indices: &[usize],
    workers: usize,
) {
    if indices.is_empty() {
        return;
    }
    let jobs = run_parallel_jobs(indices, workers, |_, &index| {
        let entry = &entries[index];
        let captured = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            crate::runtime::capture_output(|| install_prebuilt_entry(kind, entry))
        }));
        match captured {
            Ok((outcome, logs)) => JobResult { outcome, logs },
            Err(_) => JobResult {
                outcome: JobOutcome::Failed(
                    "internal panic while installing prebuilt addon".to_string(),
                ),
                logs: Vec::new(),
            },
        }
    });
    for (position, result) in jobs {
        let index = indices[position];
        match results[index].as_mut() {
            Some(existing) => {
                existing.logs.extend(result.logs);
                existing.outcome = result.outcome;
            }
            None => results[index] = Some(result),
        }
    }
}

fn install_prebuilt_entry(kind: AddonKind, entry: &CatalogEntry) -> JobOutcome {
    let name = entry.install_name();
    match resolve(kind, entry) {
        Ok(Some(artifact)) => match install(kind, name, entry, &artifact, None) {
            Ok(()) => JobOutcome::Installed,
            Err(err) => JobOutcome::Failed(err),
        },
        Ok(None) => JobOutcome::NoArtifact,
        Err(err) => JobOutcome::Failed(err),
    }
}

fn is_transient_error(error: &str) -> bool {
    let lower = error.to_ascii_lowercase();
    let permanent_status = [
        "http 400",
        "http 401",
        "http 403",
        "http 404",
        "status: 400",
        "status: 401",
        "status: 403",
        "status: 404",
        "invalid manifest",
        "invalid artifact index",
    ];
    if permanent_status.iter().any(|needle| lower.contains(needle)) {
        return false;
    }
    let transient = [
        "http 5",
        "http 429",
        "status: 5",
        "status: 429",
        "timed out",
        "timeout",
        "connection",
        "temporarily",
        "reset by peer",
        "dns error",
        "failed to download",
        "failed to fetch",
        "failed to read",
    ];
    transient.iter().any(|needle| lower.contains(needle))
}

fn run_parallel_jobs<T, R>(
    items: &[T],
    workers: usize,
    f: impl Fn(usize, &T) -> R + Sync,
) -> Vec<(usize, R)>
where
    T: Sync,
    R: Send,
{
    use std::sync::atomic::{AtomicUsize, Ordering};

    if items.is_empty() {
        return Vec::new();
    }
    let worker_count = workers.max(1).min(items.len());
    let next = AtomicUsize::new(0);
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        for _ in 0..worker_count {
            let tx = tx.clone();
            let next = &next;
            let f = &f;
            scope.spawn(move || {
                loop {
                    let position = next.fetch_add(1, Ordering::Relaxed);
                    if position >= items.len() {
                        break;
                    }
                    let result = f(position, &items[position]);
                    if tx.send((position, result)).is_err() {
                        break;
                    }
                }
            });
        }
        drop(tx);
    });
    let mut collected = Vec::with_capacity(items.len());
    while let Ok(item) = rx.recv() {
        collected.push(item);
    }
    collected.sort_by_key(|(position, _)| *position);
    collected
}

fn expected_sha(override_value: Option<&str>, published: &str) -> Result<String, String> {
    match override_value {
        Some(value) => normalize_sha256(value),
        None => Ok(published.to_string()),
    }
}

fn install_native(
    kind: AddonKind,
    name: &str,
    url: &str,
    sha256: &str,
    target: &str,
    directory: &std::path::Path,
) -> Result<(), String> {
    crate::runtime::info(format!(
        "Downloading native {} '{}' from {}...",
        kind.label(),
        name,
        url
    ));
    let bytes = crate::net::fetch_bytes(
        url,
        ARTIFACT_LIMIT,
        Duration::from_secs(ARTIFACT_TIMEOUT_SECS),
    )?;
    verify_sha256(&bytes, sha256).map_err(|err| {
        format!(
            "Refusing to install native {} '{}' from '{}': {}",
            kind.label(),
            name,
            url,
            err
        )
    })?;
    if !looks_like_executable(&bytes) {
        return Err(format!(
            "Downloaded file from '{}' is not a native executable",
            url
        ));
    }
    crate::runtime::info(format!("Verified SHA-256 {}", sha256));

    fs::create_dir_all(directory).map_err(|err| {
        format!(
            "Failed to create {} directory '{}': {}",
            kind.label(),
            directory.display(),
            err
        )
    })?;
    let destination = directory.join(kind.binary_name(name));
    crate::atomic_fs::write_atomic(&destination, &bytes)
        .map_err(|err| format!("Failed to write '{}': {}", destination.display(), err))?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&destination, fs::Permissions::from_mode(0o755)).map_err(|err| {
            format!(
                "Failed to make '{}' executable: {}",
                destination.display(),
                err
            )
        })?;
    }

    crate::runtime::info(format!(
        "Installed native {} '{}' ({}) to {}",
        kind.label(),
        name,
        target,
        destination.display()
    ));
    Ok(())
}

fn fetch_manifest(url: &str) -> Result<Option<Manifest>, String> {
    let Some(body) = crate::net::fetch_bytes_optional(
        url,
        MANIFEST_LIMIT,
        Duration::from_secs(MANIFEST_TIMEOUT_SECS),
    )?
    else {
        return Ok(None);
    };
    let mut manifest: Manifest = serde_json::from_slice(&body)
        .map_err(|err| format!("Invalid manifest '{}': {}", url, err))?;
    if manifest.manifest_version == 0 {
        manifest.manifest_version = MANIFEST_VERSION;
    }
    Ok(Some(manifest))
}

fn fetch_artifacts(url: &str) -> Result<Option<NativeArtifacts>, String> {
    let Some(body) = crate::net::fetch_bytes_optional(
        url,
        MANIFEST_LIMIT,
        Duration::from_secs(MANIFEST_TIMEOUT_SECS),
    )?
    else {
        return Ok(None);
    };
    let artifacts: NativeArtifacts = serde_json::from_slice(&body)
        .map_err(|err| format!("Invalid artifact index '{}': {}", url, err))?;
    Ok(Some(artifacts))
}

fn manifest_matches(kind: AddonKind, manifest: &Manifest) -> bool {
    let Some(kind_name) = manifest.kind.as_deref() else {
        return true;
    };
    match kind {
        AddonKind::Plugin => matches!(kind_name, "info_provider" | "logo_animation"),
        AddonKind::Effect => kind_name == "effect",
        AddonKind::Extension => kind_name == "config_provider",
        AddonKind::Command => kind_name == "command",
        AddonKind::Layer => kind_name == "layer",
    }
}

fn default_repo(kind: AddonKind) -> Option<String> {
    match kind {
        AddonKind::Plugin => Some(crate::plugins::default_plugin_repo()),
        AddonKind::Effect => Some(crate::effects::default_effect_repo()),
        AddonKind::Extension => Some(crate::extensions::DEFAULT_EXTENSION_REPO.to_string()),
        AddonKind::Command => Some(crate::commands::default_command_repo()),
        AddonKind::Layer => Some(crate::layers::default_layer_repo()),
    }
}

/// Builds the raw GitHub base URL for a repository and reference.
fn raw_base(repo: &str, reference: &str) -> Option<String> {
    let repo = repo.trim_end_matches('/').trim_end_matches(".git");
    let rest = repo.strip_prefix("https://github.com/")?;
    let mut parts = rest.split('/');
    let owner = parts.next()?;
    let name = parts.next()?;
    if parts.next().is_some() || owner.is_empty() || name.is_empty() {
        return None;
    }
    if !safe_reference(reference) {
        return None;
    }
    Some(format!(
        "https://raw.githubusercontent.com/{}/{}/{}",
        owner, name, reference
    ))
}

fn safe_reference(reference: &str) -> bool {
    !reference.is_empty()
        && !reference.contains("..")
        && !reference.contains('?')
        && !reference.contains('#')
        && !reference.contains('\\')
        && !reference
            .chars()
            .any(|ch| ch.is_control() || ch.is_whitespace())
}

fn repo_file_url(base: &str, path: &str, file: &str) -> String {
    if path.is_empty() {
        format!("{base}/{file}")
    } else {
        format!("{base}/{path}/{file}")
    }
}

fn safe_repo_path(path: &str) -> Result<String, String> {
    let path = path.trim_matches('/');
    if path.is_empty() {
        return Err("Catalog entry has an empty path".to_string());
    }
    if path == "." {
        return Ok(String::new());
    }
    let mut parts = Vec::new();
    for part in path.split('/') {
        if part.is_empty() || part == "." || part == ".." || part.contains('\\') {
            return Err(format!("Invalid catalog path '{}'", path));
        }
        parts.push(part);
    }
    Ok(parts.join("/"))
}

/// Target keys accepted in `xfetch-artifacts.json`, most specific first.
pub fn host_target_keys() -> Vec<String> {
    let arch = std::env::consts::ARCH;
    let os = std::env::consts::OS;
    let mut keys = vec![host_triple(arch, os)];
    keys.push(format!("{}-{}", os, arch));
    keys.push(format!("{}-{}", arch, os));
    if os == "macos" {
        keys.push("universal-apple-darwin".to_string());
    }
    keys.dedup();
    keys
}

fn host_triple(arch: &str, os: &str) -> String {
    match os {
        "linux" => {
            if cfg!(target_env = "musl") {
                format!("{}-unknown-linux-musl", arch)
            } else if cfg!(target_env = "gnu") {
                format!("{}-unknown-linux-gnu", arch)
            } else {
                format!("{}-unknown-linux", arch)
            }
        }
        "macos" => format!("{}-apple-darwin", arch),
        "windows" => format!("{}-pc-windows-msvc", arch),
        "freebsd" => format!("{}-unknown-freebsd", arch),
        "netbsd" => format!("{}-unknown-netbsd", arch),
        "openbsd" => format!("{}-unknown-openbsd", arch),
        _ => format!("{}-unknown-{}", arch, os),
    }
}

fn looks_like_executable(bytes: &[u8]) -> bool {
    if bytes.starts_with(b"\x7fELF") || bytes.starts_with(b"MZ") {
        return true;
    }
    matches!(
        bytes.get(..4),
        Some(
            [0xfe, 0xed, 0xfa, 0xce]
                | [0xfe, 0xed, 0xfa, 0xcf]
                | [0xce, 0xfa, 0xed, 0xfe]
                | [0xcf, 0xfa, 0xed, 0xfe]
                | [0xca, 0xfe, 0xba, 0xbe]
                | [0xbe, 0xba, 0xfe, 0xca]
        )
    )
}

#[cfg(test)]
mod tests;
