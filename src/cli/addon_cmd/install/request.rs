pub(crate) struct AddonInstallRequest {
    pub(crate) path: Option<String>,
    pub(crate) repo: Option<String>,
    pub(crate) sha256: Option<String>,
    pub(crate) name: Option<String>,
    pub(crate) manifest: Option<String>,
    pub(crate) all: bool,
    pub(crate) force: bool,
    pub(crate) prebuilt: bool,
    pub(crate) source: bool,
    pub(crate) sequential: bool,
}
