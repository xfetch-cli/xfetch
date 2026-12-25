#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ModuleRow {
    pub key: Option<String>,
    pub title: Option<String>,
    pub depth: usize,
    pub path: Vec<usize>,
}

impl ModuleRow {
    pub(crate) fn is_group(&self) -> bool {
        self.title.is_some()
    }

    pub(crate) fn label(&self) -> &str {
        self.key
            .as_deref()
            .or(self.title.as_deref())
            .unwrap_or_default()
    }
}
