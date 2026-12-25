use crate::config::Config;

pub(super) enum Row {
    Line(String),
    Template { tpl: String, title: String },
}

pub(super) struct GroupCtx<'a> {
    pub(super) title_tpl: &'a str,
    pub(super) divider_tpl: &'a str,
    pub(super) between: &'a str,
    pub(super) module_top_tpl: &'a str,
    pub(super) module_bottom_tpl: &'a str,
    pub(super) config: &'a Config,
}
