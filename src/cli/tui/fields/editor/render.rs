use super::state::Editor;

impl Editor {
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
