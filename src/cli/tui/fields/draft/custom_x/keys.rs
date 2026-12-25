use crate::cli::tui::fields::targets::CustomXField;

pub(in crate::cli::tui::fields::draft) fn custom_x_key(field: CustomXField) -> &'static str {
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
