//! Fallback helper for empty optional text values.

pub(super) trait NonEmptyOption {
    fn or_else_nonempty(self, fallback: String) -> String;
}

impl NonEmptyOption for String {
    fn or_else_nonempty(self, fallback: String) -> String {
        if self.is_empty() { fallback } else { self }
    }
}
