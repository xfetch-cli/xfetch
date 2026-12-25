use super::cursor::Parser;

impl<'a> Parser<'a> {
    pub(super) fn skip_value(&mut self) -> bool {
        self.skip_ws();
        match self.peek() {
            Some(b'{') => self.skip_object(),
            Some(b'[') => self.skip_array(),
            Some(b'"') => self.skip_string(),
            Some(_) => {
                while let Some(byte) = self.peek() {
                    if byte.is_ascii_whitespace() || matches!(byte, b',' | b'}' | b']') {
                        break;
                    }
                    if byte == b'/'
                        && matches!(self.bytes.get(self.pos + 1), Some(b'/') | Some(b'*'))
                    {
                        break;
                    }
                    self.pos += 1;
                }
                true
            }
            None => false,
        }
    }

    pub(super) fn skip_object(&mut self) -> bool {
        if self.bump() != Some(b'{') {
            return false;
        }
        loop {
            self.skip_ws();
            if self.peek() == Some(b'}') {
                self.pos += 1;
                return true;
            }
            if !self.skip_string() {
                return false;
            }
            self.skip_ws();
            if self.bump() != Some(b':') {
                return false;
            }
            if !self.skip_value() {
                return false;
            }
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b'}') => {
                    self.pos += 1;
                    return true;
                }
                _ => return false,
            }
        }
    }

    pub(super) fn skip_array(&mut self) -> bool {
        if self.bump() != Some(b'[') {
            return false;
        }
        loop {
            self.skip_ws();
            if self.peek() == Some(b']') {
                self.pos += 1;
                return true;
            }
            if !self.skip_value() {
                return false;
            }
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b']') => {
                    self.pos += 1;
                    return true;
                }
                _ => return false,
            }
        }
    }
}
