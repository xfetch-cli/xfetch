use super::EditorTarget;

#[derive(Debug, Clone)]
pub(crate) struct Editor {
    pub target: EditorTarget,
    pub buffer: String,
    pub cursor: usize,
    undo: Vec<(String, usize)>,
    redo: Vec<(String, usize)>,
}

impl Editor {
    pub(crate) fn new(target: EditorTarget, buffer: String) -> Self {
        let cursor = buffer.chars().count();
        Self {
            target,
            buffer,
            cursor,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    fn byte_index(&self, char_index: usize) -> usize {
        self.buffer
            .char_indices()
            .nth(char_index)
            .map(|(byte, _)| byte)
            .unwrap_or(self.buffer.len())
    }

    fn remember(&mut self) {
        self.undo.push((self.buffer.clone(), self.cursor));
        if self.undo.len() > 64 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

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

    pub(crate) fn move_left(&mut self) {
        self.cursor = self.cursor.saturating_sub(1);
    }

    pub(crate) fn move_right(&mut self) {
        self.cursor = (self.cursor + 1).min(self.buffer.chars().count());
    }

    pub(crate) fn home(&mut self) {
        self.cursor = 0;
    }

    pub(crate) fn end(&mut self) {
        self.cursor = self.buffer.chars().count();
    }

    pub(crate) fn undo(&mut self) {
        if let Some((buffer, cursor)) = self.undo.pop() {
            self.redo
                .push((std::mem::replace(&mut self.buffer, buffer), self.cursor));
            self.cursor = cursor;
        }
    }

    pub(crate) fn redo(&mut self) {
        if let Some((buffer, cursor)) = self.redo.pop() {
            self.undo
                .push((std::mem::replace(&mut self.buffer, buffer), self.cursor));
            self.cursor = cursor;
        }
    }

    pub(crate) fn display(&self, label: &str, width: usize) -> String {
        let prefix = format!("{:<10} ", label);
        let prefix_len = prefix.chars().count();
        let avail = width.saturating_sub(prefix_len + 1).max(8);
        let chars: Vec<char> = self.buffer.chars().collect();
        let mut start = 0usize;
        if self.cursor >= avail {
            start = self.cursor + 1 - avail;
        }
        let mut out = prefix;
        let mut used = 0usize;
        let show_cursor = self.cursor >= start;
        for (index, ch) in chars.iter().enumerate().skip(start) {
            if show_cursor && index == self.cursor {
                out.push('▏');
                used += 1;
                if used >= avail {
                    break;
                }
            }
            if index < self.cursor && !show_cursor {
                continue;
            }
            if used >= avail {
                break;
            }
            out.push(*ch);
            used += 1;
        }
        if show_cursor && self.cursor >= chars.len() && used < avail {
            out.push('▏');
        }
        out
    }
}
