//! Per-module presentation overrides edited by the TUI.

use crate::config::Config;
use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StyleField {
    Label,
    Icon,
    Color,
    Format,
}

impl StyleField {
    pub(crate) const ALL: [Self; 4] = [Self::Label, Self::Icon, Self::Color, Self::Format];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Label => "label",
            Self::Icon => "icon",
            Self::Color => "color",
            Self::Format => "format",
        }
    }

    fn key(self) -> &'static str {
        match self {
            Self::Label => "labels",
            Self::Icon => "icons",
            Self::Color => "colors",
            Self::Format => "formats",
        }
    }
}

#[derive(Clone)]
pub(crate) struct ModuleStyleState {
    labels: HashMap<String, String>,
    icons: HashMap<String, String>,
    colors: HashMap<String, String>,
    formats: HashMap<String, String>,
    base_labels: HashMap<String, String>,
    base_icons: HashMap<String, String>,
    base_colors: HashMap<String, String>,
    base_formats: HashMap<String, String>,
}

impl ModuleStyleState {
    pub(crate) fn new(config: &Config) -> Self {
        Self {
            labels: config.labels.clone(),
            icons: config.icons.clone(),
            colors: config.colors.clone(),
            formats: config.formats.clone(),
            base_labels: config.labels.clone(),
            base_icons: config.icons.clone(),
            base_colors: config.colors.clone(),
            base_formats: config.formats.clone(),
        }
    }

    pub(crate) fn get(&self, module: &str, field: StyleField) -> String {
        self.map(field).get(module).cloned().unwrap_or_default()
    }

    pub(crate) fn set(&mut self, module: &str, field: StyleField, value: &str) {
        let map = self.map_mut(field);
        if value.is_empty() {
            map.remove(module);
        } else {
            map.insert(module.to_string(), value.to_string());
        }
    }

    pub(crate) fn apply(&self, config: &mut Config) {
        merge_overrides(&mut config.labels, &self.base_labels, &self.labels);
        merge_overrides(&mut config.icons, &self.base_icons, &self.icons);
        merge_overrides(&mut config.colors, &self.base_colors, &self.colors);
        merge_overrides(&mut config.formats, &self.base_formats, &self.formats);
    }

    pub(crate) fn extras(&self, base: &Config) -> Vec<(&'static str, Value)> {
        let mut out = Vec::new();
        for field in StyleField::ALL {
            let map = self.map(field);
            let base_map = match field {
                StyleField::Label => &base.labels,
                StyleField::Icon => &base.icons,
                StyleField::Color => &base.colors,
                StyleField::Format => &base.formats,
            };
            if map != base_map {
                out.push((
                    field.key(),
                    serde_json::to_value(map).unwrap_or_else(|_| Value::Object(Default::default())),
                ));
            }
        }
        out
    }

    fn map(&self, field: StyleField) -> &HashMap<String, String> {
        match field {
            StyleField::Label => &self.labels,
            StyleField::Icon => &self.icons,
            StyleField::Color => &self.colors,
            StyleField::Format => &self.formats,
        }
    }

    fn map_mut(&mut self, field: StyleField) -> &mut HashMap<String, String> {
        match field {
            StyleField::Label => &mut self.labels,
            StyleField::Icon => &mut self.icons,
            StyleField::Color => &mut self.colors,
            StyleField::Format => &mut self.formats,
        }
    }
}

#[cfg(test)]
mod tests;

fn merge_overrides(
    target: &mut HashMap<String, String>,
    base: &HashMap<String, String>,
    current: &HashMap<String, String>,
) {
    for key in base.keys() {
        if !current.contains_key(key) {
            target.remove(key);
        }
    }
    for (key, value) in current {
        if base.get(key) != Some(value) {
            target.insert(key.clone(), value.clone());
        }
    }
}
