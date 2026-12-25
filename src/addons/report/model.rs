/// Reason used for addons that were already present before `install --all`.
pub const ALREADY_INSTALLED: &str = "already installed";

/// One addon that was not installed during an `install --all` run.
#[derive(Debug, Clone)]
pub struct SkippedAddon {
    pub name: String,
    pub reason: String,
}

impl SkippedAddon {
    pub fn new(name: impl Into<String>, reason: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            reason: reason.into(),
        }
    }

    pub fn already_installed(name: impl Into<String>) -> Self {
        Self::new(name, ALREADY_INSTALLED)
    }

    pub fn is_already_installed(&self) -> bool {
        self.reason == ALREADY_INSTALLED
    }
}

/// Result of an `install --all` run, shared by prebuilt and source installs.
#[derive(Debug, Default)]
pub struct InstallReport {
    pub installed: Vec<String>,
    pub skipped: Vec<SkippedAddon>,
}

impl InstallReport {
    pub fn failures(&self) -> impl Iterator<Item = &SkippedAddon> {
        self.skipped
            .iter()
            .filter(|skipped| !skipped.is_already_installed())
    }

    pub fn already_installed(&self) -> impl Iterator<Item = &SkippedAddon> {
        self.skipped
            .iter()
            .filter(|skipped| skipped.is_already_installed())
    }

    pub fn failure_count(&self) -> usize {
        self.failures().count()
    }
}
