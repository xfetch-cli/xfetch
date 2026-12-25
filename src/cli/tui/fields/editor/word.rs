use super::state::Editor;

impl Editor {
    pub(crate) fn delete_word_back(&mut self) {
        if self.cursor == 0 {
            return;
        }
        let chars: Vec<char> = self.buffer.chars().collect();
        let mut start = self.cursor;
        while start > 0 && chars[start - 1].is_whitespace() {
            start -= 1;
        }
        while start > 0 && !chars[start - 1].is_whitespace() {
            start -= 1;
        }
        if start == self.cursor {
            return;
        }
        self.remember();
        let byte_start = self.byte_index(start);
        let byte_end = self.byte_index(self.cursor);
        self.buffer.replace_range(byte_start..byte_end, "");
        self.cursor = start;
    }

    pub(crate) fn kill_to_start(&mut self) {
        if self.cursor == 0 {
            return;
        }
        self.remember();
        let end = self.byte_index(self.cursor);
        self.buffer.replace_range(0..end, "");
        self.cursor = 0;
    }
}
