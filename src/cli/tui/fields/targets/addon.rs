#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum AddonField {
    Args,
    TimeoutSecs,
    Style,
    DurationMs,
    Fps,
    Loop,
    FramesPath,
}

impl AddonField {
    pub(crate) const INFO_PLUGIN: [Self; 2] = [Self::Args, Self::TimeoutSecs];
    pub(crate) const LOGO_ANIMATION: [Self; 6] = [
        Self::Style,
        Self::DurationMs,
        Self::Fps,
        Self::Loop,
        Self::TimeoutSecs,
        Self::FramesPath,
    ];
    pub(crate) const EFFECT: [Self; 5] = [
        Self::Args,
        Self::Style,
        Self::DurationMs,
        Self::Fps,
        Self::TimeoutSecs,
    ];
    pub(crate) const EXTENSION: [Self; 2] = [Self::Args, Self::TimeoutSecs];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Args => "args",
            Self::TimeoutSecs => "timeout_secs",
            Self::Style => "style",
            Self::DurationMs => "duration_ms",
            Self::Fps => "fps",
            Self::Loop => "loop",
            Self::FramesPath => "frames_path",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AddonTarget {
    Plugin,
    Effect,
    Extension,
    Layer,
}
