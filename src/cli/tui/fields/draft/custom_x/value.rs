use super::super::helpers::{number_value, string_value};
use crate::cli::tui::fields::targets::CustomXField;
use crate::ui::custom_x::CustomX;
use serde_json::Value;

pub(in crate::cli::tui::fields::draft) fn custom_x_field_value(
    custom_x: &CustomX,
    field: CustomXField,
) -> Value {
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
