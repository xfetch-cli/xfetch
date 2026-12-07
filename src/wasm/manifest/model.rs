use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Current manifest schema version.
pub const MANIFEST_VERSION: u32 = 1;
/// Name of the custom section that may embed the manifest.
pub const MANIFEST_SECTION: &str = "xfetch:manifest";

/// Where a manifest was loaded from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ManifestSource {
    /// Sidecar JSON file.
    Sidecar(PathBuf),
    /// Custom section embedded in the wasm binary.
    Embedded,
    /// No manifest present; restrictive defaults apply.
    Default,
}

impl ManifestSource {
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Sidecar(_) => "sidecar",
            Self::Embedded => "embedded",
            Self::Default => "default",
        }
    }
}

/// A loaded manifest and its provenance.
#[derive(Debug, Clone)]
pub struct LoadedManifest {
    pub manifest: Manifest,
    pub source: ManifestSource,
}

/// Capability and limit declaration for one wasm guest.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Manifest {
    pub manifest_version: u32,
    pub name: Option<String>,
    pub version: Option<String>,
    pub description: Option<String>,
    /// Informational contract: `info_provider`, `logo_animation`, `effect`,
    /// `config_provider`, `command` or `layer`.
    pub kind: Option<String>,
    /// Optional runtime hint (`core` or `component`); detection always reads
    /// the binary header, this only documents intent.
    pub runtime: Option<String>,
    /// Component export called by the host. Defaults to `run`.
    pub entry: String,
    pub capabilities: Capabilities,
    pub limits: Limits,
    /// Relative path to a prebuilt artifact inside the source directory.
    pub artifact: Option<String>,
    /// Command that builds the artifact when it is not checked in. Executed
    /// from the plugin directory by `xfetch <kind> install`.
    pub build: Option<String>,
    /// Absolute URL of a prebuilt artifact (for example a GitHub release
    /// download) used by remote installs that cannot build locally.
    pub artifact_url: Option<String>,
    /// Expected lowercase-hex SHA-256 of the downloaded artifact. When present,
    /// the installer verifies the bytes before writing them; absent keeps the
    /// legacy unverified behavior (with a warning).
    #[serde(default)]
    pub sha256: Option<String>,
}

impl Default for Manifest {
    fn default() -> Self {
        Self {
            manifest_version: MANIFEST_VERSION,
            name: None,
            version: None,
            description: None,
            kind: None,
            runtime: None,
            entry: "run".to_string(),
            capabilities: Capabilities::default(),
            limits: Limits::default(),
            artifact: None,
            build: None,
            artifact_url: None,
            sha256: None,
        }
    }
}

/// All capability allowlists. Empty means "nothing allowed".
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Capabilities {
    pub http: HttpCapability,
    pub exec: ExecCapability,
    /// Filesystem preopens. Strings mount read-only at the expanded host
    /// path; object entries control the guest path and mode.
    pub fs: Vec<FsEntry>,
    /// Environment variable names forwarded into the guest. `["*"]` forwards
    /// everything (discouraged).
    pub env: Vec<String>,
    /// Whether `wasi:cli` argument access is granted. The host always passes
    /// the guest name as `argv[0]`.
    pub args: bool,
}

/// HTTP allowlist; patterns glob-match the full URL.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct HttpCapability {
    pub allow: Vec<String>,
}

/// Process execution allowlist and environment forwarding for `exec`.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ExecCapability {
    pub allow: Vec<String>,
    /// Environment names the guest may forward to the child process, on top
    /// of the parent environment inherited by `Command` defaults.
    pub env: Vec<String>,
}

/// One filesystem preopen.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum FsEntry {
    /// `"~/.config/xfetch"`: read-only mount at the expanded host path.
    Path(String),
    /// Explicit mount with a guest path and mode.
    Mount {
        host: String,
        guest: String,
        #[serde(default)]
        mode: FsMode,
    },
}

/// Access mode for a filesystem mount.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FsMode {
    /// Read-only.
    #[default]
    Ro,
    /// Read-write.
    Rw,
}

/// Runtime limits. Every field has a safe default even without a manifest.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Limits {
    /// Wall-clock deadline for the whole guest invocation, in milliseconds.
    pub timeout_ms: u64,
    /// Linear memory cap per memory, in mebibytes.
    pub memory_mb: u64,
    /// Cap for the JSON response written to stdout, in kibibytes.
    pub output_kb: u64,
    /// Cap for a single host-call response, in kibibytes.
    pub host_call_kb: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            timeout_ms: 30_000,
            memory_mb: 256,
            output_kb: 4 * 1024,
            host_call_kb: 4 * 1024,
        }
    }
}

impl Limits {
    /// Output cap in bytes.
    pub fn output_bytes(&self) -> usize {
        (self.output_kb as usize).saturating_mul(1024)
    }

    /// Host-call response cap in bytes.
    pub fn host_call_bytes(&self) -> usize {
        (self.host_call_kb as usize).saturating_mul(1024)
    }

    /// Linear memory cap in bytes.
    pub fn memory_bytes(&self) -> usize {
        (self.memory_mb as usize).saturating_mul(1024 * 1024)
    }
}
