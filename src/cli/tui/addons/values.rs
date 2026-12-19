use super::*;

impl AddonState {
    pub(crate) fn extras(&self, base: &Config) -> Vec<(&'static str, Value)> {
        let mut out = Vec::new();
        if self.info_plugins != base.info_plugins {
            out.push((
                "info_plugins",
                serde_json::to_value(&self.info_plugins).unwrap_or_default(),
            ));
        }
        if self.logo_animation != base.logo_animation {
            out.push((
                "logo_animation",
                serde_json::to_value(&self.logo_animation).unwrap_or(serde_json::Value::Null),
            ));
        }
        if self.effects_value() != base.effects {
            out.push((
                "effects",
                serde_json::to_value(self.effects_value()).unwrap_or(serde_json::Value::Null),
            ));
        }
        if self.providers != base.config_providers {
            out.push((
                "config_providers",
                serde_json::to_value(&self.providers).unwrap_or_default(),
            ));
        }
        if self.layer_configs != base.layers {
            out.push((
                "layers",
                serde_json::to_value(&self.layer_configs).unwrap_or_default(),
            ));
        }
        out
    }
}

pub(super) fn addon_item(
    kind: AddonKind,
    name: String,
    path: &std::path::Path,
    config: &Config,
) -> AddonItem {
    let entry = AddonEntry::load(kind, &name, path, config);
    AddonItem {
        name,
        kind: entry.manifest_kind().to_string(),
        description: entry.description().map(str::to_string),
    }
}

pub(super) fn logo_option(config: Option<&LogoAnimationConfig>, field: AddonField) -> String {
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

pub(super) fn frame_path_option(config: &LogoAnimationConfig) -> String {
    match &config.frames_path {
        Some(FramePaths::Single(path)) => path.clone(),
        Some(FramePaths::Multiple(paths)) => serde_json::to_string(paths).unwrap_or_default(),
        None => String::new(),
    }
}

pub(super) fn parse_frame_path(value: &str) -> Result<Option<FramePaths>, String> {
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

pub(super) fn json_option(value: &Option<Value>) -> String {
    value
        .as_ref()
        .and_then(|value| serde_json::to_string(value).ok())
        .unwrap_or_default()
}

pub(super) fn number_option<T: ToString>(value: Option<T>) -> String {
    value.map(|value| value.to_string()).unwrap_or_default()
}

pub(super) fn optional_string(value: &str) -> Option<String> {
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

pub(super) fn parse_json_option(value: &str) -> Result<Option<Value>, String> {
    if value.trim().is_empty() {
        return Ok(None);
    }
    serde_json::from_str::<Value>(value)
        .map(Some)
        .map_err(|err| format!("args must be valid JSON: {err}"))
}

pub(super) fn parse_number_option<T>(value: &str) -> Result<Option<T>, String>
where
    T: std::str::FromStr,
{
    if value.trim().is_empty() {
        return Ok(None);
    }
    value
        .trim()
        .parse::<T>()
        .map(Some)
        .map_err(|_| "value must be a number".to_string())
}

pub(super) fn parse_bool(value: &str, label: &str) -> Result<bool, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "yes" | "1" => Ok(true),
        "off" | "false" | "no" | "0" => Ok(false),
        _ => Err(format!("{label} must be on or off")),
    }
}
