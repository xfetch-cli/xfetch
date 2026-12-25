use super::super::template::CustomX;
use crate::config::Config;

pub(super) struct Settings {
    pub(super) cx: CustomX,
    pub(super) left: String,
    pub(super) right: String,
    pub(super) fill: String,
    pub(super) padding: usize,
    pub(super) title_tpl: String,
    pub(super) divider_tpl: String,
    pub(super) module_top_tpl: String,
    pub(super) module_bottom_tpl: String,
    pub(super) between: String,
    pub(super) top_tpl: String,
    pub(super) bottom_tpl: String,
}

impl Settings {
    pub(super) fn resolve(config: &Config) -> Self {
        let cx = config.custom_x.clone().unwrap_or_default();
        let left = cx.left.clone().unwrap_or_default();
        let right = cx.right.clone().unwrap_or_default();
        let fill = cx.fill.clone().unwrap_or_else(|| "─".to_string());
        let padding = cx.padding.unwrap_or(1);
        let title_tpl = cx.group_title.clone().unwrap_or_default();
        let divider_tpl = cx.divider.clone().unwrap_or_default();
        let module_top_tpl = cx.module_top.clone().unwrap_or_default();
        let module_bottom_tpl = cx.module_bottom.clone().unwrap_or_default();
        let between = cx
            .divider_between
            .clone()
            .unwrap_or_else(|| "groups".to_string());
        let top_tpl = cx
            .top
            .clone()
            .unwrap_or_else(|| "╭─ {title}{fill}╮".to_string());
        let bottom_tpl = cx.bottom.clone().unwrap_or_else(|| "╰{fill}╯".to_string());
        Self {
            cx,
            left,
            right,
            fill,
            padding,
            title_tpl,
            divider_tpl,
            module_top_tpl,
            module_bottom_tpl,
            between,
            top_tpl,
            bottom_tpl,
        }
    }
}
