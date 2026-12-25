use super::state::Editor;

impl Editor {
    pub(crate) fn insert_str(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        let normalized: String = text
            .chars()
            .filter_map(|ch| match ch {
                '\n' | '\r' | '\t' => Some(' '),
                other if other.is_control() => None,
                other => Some(other),
            })
            .collect();
        if normalized.is_empty() {
            return;
        }
        self.remember();
        let byte = self.byte_index(self.cursor);
        self.buffer.insert_str(byte, &normalized);
        self.cursor += normalized.chars().count();
    }

    pub(crate) fn insert_char(&mut self, ch: char) {
        if ch.is_control() {
            return;
        }
        self.remember();
        let byte = self.byte_index(self.cursor);
        self.buffer.insert(byte, ch);
        self.cursor += 1;
    }

    pub(crate) fn backspace(&mut self) {
        if self.cursor == 0 {
            return;
        }
        self.remember();
        let start = self.byte_index(self.cursor - 1);
        let end = self.byte_index(self.cursor);
        self.buffer.replace_range(start..end, "");
        self.cursor -= 1;
    }

    pub(crate) fn delete(&mut self) {
        if self.cursor >= self.buffer.chars().count() {
            return;
        }
        self.remember();
        let start = self.byte_index(self.cursor);
        let end = self.byte_index(self.cursor + 1);
        self.buffer.replace_range(start..end, "");
    }
}
