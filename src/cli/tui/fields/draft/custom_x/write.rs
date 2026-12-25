use super::super::helpers::{parse_optional_number, parse_string_list};
use super::super::state::{ConfigDraft, Dirty};
use crate::cli::tui::fields::targets::CustomXField;
use crate::ui::custom_x::CustomXWidth;

impl ConfigDraft {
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
