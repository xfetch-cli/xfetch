//! Editable option rows.

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Field {
    Layout,
    Theme,
    ShowKeys,
    ShowColors,
    Module(String),
}

pub(crate) fn build(module_keys: &[String]) -> Vec<Field> {
    let mut fields = vec![
        Field::Layout,
        Field::Theme,
        Field::ShowKeys,
        Field::ShowColors,
    ];
    fields.extend(module_keys.iter().cloned().map(Field::Module));
    fields
}

pub(crate) fn label(field: &Field) -> String {
    match field {
        Field::Layout => "layout".to_string(),
        Field::Theme => "theme".to_string(),
        Field::ShowKeys => "show_keys".to_string(),
        Field::ShowColors => "show_colors".to_string(),
        Field::Module(key) => key.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_global_fields_before_modules() {
        let fields = build(&["os".to_string(), "cpu".to_string()]);
        assert_eq!(fields.len(), 6);
        assert_eq!(fields[0], Field::Layout);
        assert_eq!(fields[4], Field::Module("os".to_string()));
    }
}
