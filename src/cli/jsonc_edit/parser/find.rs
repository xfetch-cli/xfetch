use std::ops::Range;

use super::super::path::Segment;
use super::cursor::Parser;

impl<'a> Parser<'a> {
    pub(in crate::cli::jsonc_edit) fn find(&mut self, path: &[Segment]) -> Option<Range<usize>> {
        self.skip_ws();
        if path.is_empty() {
            let start = self.pos;
            if self.skip_value() {
                return Some(start..self.pos);
            }
            return None;
        }

        match &path[0] {
            Segment::Key(key) => {
                if self.bump() != Some(b'{') {
                    return None;
                }
                loop {
                    self.skip_ws();
                    if self.peek() == Some(b'}') {
                        return None;
                    }
                    let found_key = self.parse_string()?;
                    self.skip_ws();
                    if self.bump() != Some(b':') {
                        return None;
                    }
                    if found_key == *key {
                        return self.find(&path[1..]);
                    }
                    if !self.skip_value() {
                        return None;
                    }
                    self.skip_ws();
                    match self.peek() {
                        Some(b',') => self.pos += 1,
                        Some(b'}') => return None,
                        _ => return None,
                    }
                }
            }
            Segment::Index(index) => {
                if self.bump() != Some(b'[') {
                    return None;
                }
                let mut current = 0usize;
                loop {
                    self.skip_ws();
                    if self.peek() == Some(b']') {
                        return None;
                    }
                    if current == *index {
                        return self.find(&path[1..]);
                    }
                    if !self.skip_value() {
                        return None;
                    }
                    self.skip_ws();
                    match self.peek() {
                        Some(b',') => {
                            self.pos += 1;
                            current += 1;
                        }
                        Some(b']') => return None,
                        _ => return None,
                    }
                }
            }
        }
    }
}
