use std::ops::Range;

use super::cursor::Parser;

impl<'a> Parser<'a> {
    pub(in crate::cli::jsonc_edit) fn find_array_elements(&mut self) -> Option<Vec<Range<usize>>> {
        if self.bump() != Some(b'[') {
            return None;
        }
        let mut elements = Vec::new();
        loop {
            self.skip_ws();
            if self.peek() == Some(b']') {
                self.pos += 1;
                return Some(elements);
            }
            let start = self.pos;
            if !self.skip_value() {
                return None;
            }
            elements.push(start..self.pos);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return Some(elements);
                }
                _ => return None,
            }
        }
    }
}
