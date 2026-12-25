use super::super::state::ConfigDraft;
use crate::cli::tui::fields::targets::CustomXField;
use crate::ui::custom_x::CustomXWidth;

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
}
