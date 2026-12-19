use super::super::targets::CustomXField;
use super::helpers::{number_value, parse_optional_number, parse_string_list, string_value};
use super::{ConfigDraft, Dirty};
use crate::ui::custom_x::{CustomX, CustomXWidth};
use serde_json::Value;

impl ConfigDraft {
    pub(crate) fn custom_x_text(&self, field: CustomXField) -> String {
        match field {
            CustomXField::Top => self.custom_x.top.clone().unwrap_or_default(),
            CustomXField::Bottom => self.custom_x.bottom.clone().unwrap_or_default(),
            CustomXField::Left => self.custom_x.left.clone().unwrap_or_default(),
            CustomXField::Right => self.custom_x.right.clone().unwrap_or_default(),
            CustomXField::Fill => self.custom_x.fill.clone().unwrap_or_default(),
            CustomXField::Padding => self
                .custom_x
                .padding
                .map(|v| v.to_string())
                .unwrap_or_default(),
            CustomXField::Width => match &self.custom_x.width {
                Some(CustomXWidth::Fixed(value)) => value.to_string(),
                Some(CustomXWidth::Mode(mode)) => mode.clone(),
                None => String::new(),
            },
            CustomXField::FullMargin => self
                .custom_x
                .full_margin
                .map(|v| v.to_string())
                .unwrap_or_default(),
            CustomXField::GroupTitle => self.custom_x.group_title.clone().unwrap_or_default(),
            CustomXField::Divider => self.custom_x.divider.clone().unwrap_or_default(),
            CustomXField::DividerBetween => {
                self.custom_x.divider_between.clone().unwrap_or_default()
            }
            CustomXField::ModuleTop => self.custom_x.module_top.clone().unwrap_or_default(),
            CustomXField::ModuleBottom => self.custom_x.module_bottom.clone().unwrap_or_default(),
            CustomXField::HeaderLines => {
                serde_json::to_string(&self.custom_x.header_lines).unwrap_or_default()
            }
            CustomXField::FooterLines => {
                serde_json::to_string(&self.custom_x.footer_lines).unwrap_or_default()
            }
        }
    }

    pub(crate) fn set_custom_x_text(
        &mut self,
        field: CustomXField,
        value: &str,
    ) -> Result<(), String> {
        match field {
            CustomXField::Top => self.custom_x.top = Some(value.to_string()),
            CustomXField::Bottom => self.custom_x.bottom = Some(value.to_string()),
            CustomXField::Left => self.custom_x.left = Some(value.to_string()),
            CustomXField::Right => self.custom_x.right = Some(value.to_string()),
            CustomXField::Fill => self.custom_x.fill = Some(value.to_string()),
            CustomXField::Padding => {
                self.custom_x.padding = parse_optional_number(value, "custom_x.padding")?
            }
            CustomXField::Width => {
                self.custom_x.width = match value.trim() {
                    "" => None,
                    value => match value.parse::<usize>() {
                        Ok(width) => Some(CustomXWidth::Fixed(width)),
                        Err(_) => Some(CustomXWidth::Mode(value.to_string())),
                    },
                };
            }
            CustomXField::FullMargin => {
                self.custom_x.full_margin = parse_optional_number(value, "custom_x.full_margin")?
            }
            CustomXField::GroupTitle => self.custom_x.group_title = Some(value.to_string()),
            CustomXField::Divider => self.custom_x.divider = Some(value.to_string()),
            CustomXField::DividerBetween => self.custom_x.divider_between = Some(value.to_string()),
            CustomXField::ModuleTop => self.custom_x.module_top = Some(value.to_string()),
            CustomXField::ModuleBottom => self.custom_x.module_bottom = Some(value.to_string()),
            CustomXField::HeaderLines => {
                self.custom_x.header_lines = parse_string_list(value, "custom_x.header_lines")?
            }
            CustomXField::FooterLines => {
                self.custom_x.footer_lines = parse_string_list(value, "custom_x.footer_lines")?
            }
        }
        self.dirty.insert(Dirty::CustomX(field));
        Ok(())
    }
}

pub(super) fn custom_x_key(field: CustomXField) -> &'static str {
    match field {
        CustomXField::Top => "custom_x.top",
        CustomXField::Bottom => "custom_x.bottom",
        CustomXField::Left => "custom_x.left",
        CustomXField::Right => "custom_x.right",
        CustomXField::Fill => "custom_x.fill",
        CustomXField::Padding => "custom_x.padding",
        CustomXField::Width => "custom_x.width",
        CustomXField::FullMargin => "custom_x.full_margin",
        CustomXField::GroupTitle => "custom_x.group_title",
        CustomXField::Divider => "custom_x.divider",
        CustomXField::DividerBetween => "custom_x.divider_between",
        CustomXField::ModuleTop => "custom_x.module_top",
        CustomXField::ModuleBottom => "custom_x.module_bottom",
        CustomXField::HeaderLines => "custom_x.header_lines",
        CustomXField::FooterLines => "custom_x.footer_lines",
    }
}

pub(super) fn custom_x_field_value(custom_x: &CustomX, field: CustomXField) -> Value {
    match field {
        CustomXField::Top => string_value(&custom_x.top),
        CustomXField::Bottom => string_value(&custom_x.bottom),
        CustomXField::Left => string_value(&custom_x.left),
        CustomXField::Right => string_value(&custom_x.right),
        CustomXField::Fill => string_value(&custom_x.fill),
        CustomXField::Padding => number_value(custom_x.padding),
        CustomXField::Width => match &custom_x.width {
            Some(width) => serde_json::to_value(width).unwrap_or(Value::Null),
            None => Value::Null,
        },
        CustomXField::FullMargin => number_value(custom_x.full_margin),
        CustomXField::GroupTitle => string_value(&custom_x.group_title),
        CustomXField::Divider => string_value(&custom_x.divider),
        CustomXField::DividerBetween => string_value(&custom_x.divider_between),
        CustomXField::ModuleTop => string_value(&custom_x.module_top),
        CustomXField::ModuleBottom => string_value(&custom_x.module_bottom),
        CustomXField::HeaderLines => {
            serde_json::to_value(&custom_x.header_lines).unwrap_or_default()
        }
        CustomXField::FooterLines => {
            serde_json::to_value(&custom_x.footer_lines).unwrap_or_default()
        }
    }
}
