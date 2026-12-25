use super::super::*;
use super::options::number_option;

pub(in crate::cli::tui::addons) fn logo_option(
    config: Option<&LogoAnimationConfig>,
    field: AddonField,
) -> String {
    let Some(config) = config else {
        return String::new();
    };
    match field {
        AddonField::Style => config.style.clone().unwrap_or_default(),
        AddonField::DurationMs => number_option(config.duration_ms),
        AddonField::Fps => number_option(config.fps),
        AddonField::Loop => config.loop_enabled.unwrap_or(false).to_string(),
        AddonField::TimeoutSecs => number_option(config.timeout_secs),
        AddonField::FramesPath => frame_path_option(config),
        AddonField::Args => String::new(),
    }
}

pub(in crate::cli::tui::addons) fn frame_path_option(config: &LogoAnimationConfig) -> String {
    match &config.frames_path {
        Some(FramePaths::Single(path)) => path.clone(),
        Some(FramePaths::Multiple(paths)) => serde_json::to_string(paths).unwrap_or_default(),
        None => String::new(),
    }
}

pub(in crate::cli::tui::addons) fn parse_frame_path(
    value: &str,
) -> Result<Option<FramePaths>, String> {
    if value.trim().is_empty() {
        return Ok(None);
    }
    if value.trim_start().starts_with('[') {
        let paths: Vec<String> = serde_json::from_str(value)
            .map_err(|_| "frames_path must be a path or a JSON string array".to_string())?;
        if paths.is_empty() {
            Ok(None)
        } else {
            Ok(Some(FramePaths::Multiple(paths)))
        }
    } else {
        Ok(Some(FramePaths::Single(value.to_string())))
    }
}
