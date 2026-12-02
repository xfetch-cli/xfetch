//! Shared host-call types and per-invocation context.

use crate::wasm::GuestKind;
use crate::wasm::policy::Policy;
use serde_json::Value;
use std::time::{Duration, Instant};

/// Per-invocation host context: resolved policy, deadline and guest name.
#[derive(Debug, Clone)]
pub struct HostContext {
    pub policy: Policy,
    pub deadline: Instant,
    pub name: String,
    pub kind: GuestKind,
}

impl HostContext {
    /// Time left before the invocation deadline; zero when exhausted.
    pub fn remaining(&self) -> Duration {
        self.deadline.saturating_duration_since(Instant::now())
    }
}

/// Machine-readable failure category returned to guests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostErrorKind {
    /// The manifest does not allow the requested capability.
    Denied,
    /// The operation failed at runtime.
    Failed,
    /// The operation exceeded its deadline.
    Timeout,
    /// The payload exceeded the configured size limit.
    TooLarge,
    /// The host does not implement the requested operation.
    Unsupported,
}

impl HostErrorKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Denied => "denied",
            Self::Failed => "failed",
            Self::Timeout => "timeout",
            Self::TooLarge => "too_large",
            Self::Unsupported => "unsupported",
        }
    }
}

/// A host-call failure.
#[derive(Debug, Clone)]
pub struct HostCallError {
    pub kind: HostErrorKind,
    pub message: String,
}

impl HostCallError {
    pub fn new(kind: HostErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn denied(message: impl Into<String>) -> Self {
        Self::new(HostErrorKind::Denied, message)
    }

    pub fn failed(message: impl Into<String>) -> Self {
        Self::new(HostErrorKind::Failed, message)
    }

    pub fn timeout(message: impl Into<String>) -> Self {
        Self::new(HostErrorKind::Timeout, message)
    }

    pub fn too_large(message: impl Into<String>) -> Self {
        Self::new(HostErrorKind::TooLarge, message)
    }
}

/// Result of one host operation before JSON wrapping.
pub type HostCallResult = Result<Value, HostCallError>;
