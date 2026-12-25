#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LayerField {
    PreFetch,
    PostRender,
    Args,
    TimeoutSecs,
}

impl LayerField {
    pub(crate) const ALL: [Self; 4] = [
        Self::PreFetch,
        Self::PostRender,
        Self::Args,
        Self::TimeoutSecs,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::PreFetch => "hook pre_fetch",
            Self::PostRender => "hook post_render",
            Self::Args => "args",
            Self::TimeoutSecs => "timeout_secs",
        }
    }
}
