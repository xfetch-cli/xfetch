use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Segment {
    Key(String),
    Index(usize),
}

pub fn parse_path(path: &str) -> Vec<Segment> {
    path.split('.')
        .filter(|part| !part.is_empty())
        .map(|part| match part.parse::<usize>() {
            Ok(index) => Segment::Index(index),
            Err(_) => Segment::Key(part.to_string()),
        })
        .collect()
}

pub fn replace_value_preserving(text: &str, path: &[Segment], new_value: &str) -> Option<String> {
    let mut parser = Parser::new(text);
    let span = parser.find(path)?;
    let mut output = String::with_capacity(text.len() + new_value.len());
    output.push_str(&text[..span.start]);
    output.push_str(new_value);
    output.push_str(&text[span.end..]);
    Some(output)
}

pub fn replace_array_preserving(
    text: &str,
    path: &[Segment],
    new_value: &serde_json::Value,
) -> Option<String> {
    let array = new_value.as_array()?;
    let mut parser = Parser::new(text);
    let span = parser.find(path)?;
    let slice = text.get(span.clone())?;
    let mut array_parser = Parser::new(slice);
    let spans = array_parser.find_array_elements()?;
    let old_values: Option<Vec<serde_json::Value>> = spans
        .iter()
        .map(|element| crate::config::parse_jsonc_str_strict(&slice[element.clone()]).ok())
        .collect();
    let old_values = old_values?;
    if old_values.len() == array.len() {
        let mut updated = String::with_capacity(slice.len() + array.len() * 8);
        let mut last = 0;
        for (element, value) in spans.iter().zip(array) {
            updated.push_str(&slice[last..element.start]);
            updated.push_str(&serde_json::to_string(value).ok()?);
            last = element.end;
        }
        updated.push_str(&slice[last..]);
        let mut output = String::with_capacity(text.len() + updated.len());
        output.push_str(&text[..span.start]);
        output.push_str(&updated);
        output.push_str(&text[span.end..]);
        return Some(output);
    }
    if old_values.len() < array.len() && old_values == array[..old_values.len()] {
        let mut insertion = String::new();
        let position = spans.last().map(|element| element.end).unwrap_or(1);
        for value in &array[old_values.len()..] {
            if spans.is_empty() && insertion.is_empty() {
                insertion.push_str("\n    ");
            } else {
                insertion.push_str(",\n    ");
            }
            insertion.push_str(&serde_json::to_string(value).ok()?);
        }
        let mut updated = String::with_capacity(slice.len() + insertion.len());
        updated.push_str(&slice[..position]);
        updated.push_str(&insertion);
        updated.push_str(&slice[position..]);
        let mut output = String::with_capacity(text.len() + updated.len());
        output.push_str(&text[..span.start]);
        output.push_str(&updated);
        output.push_str(&text[span.end..]);
        return Some(output);
    }
    let encoded = serde_json::to_string(array).ok()?;
    let mut output = String::with_capacity(text.len() + encoded.len());
    output.push_str(&text[..span.start]);
    output.push_str(&encoded);
    output.push_str(&text[span.end..]);
    Some(output)
}

pub fn insert_object_key_preserving(
    text: &str,
    path: &[Segment],
    new_value: &str,
) -> Option<String> {
    let (last, parent_path) = path.split_last()?;
    let Segment::Key(key) = last else {
        return None;
    };
    let mut parser = Parser::new(text);
    let span = parser.find(parent_path)?;
    let slice = text.get(span.clone())?;
    let value: serde_json::Value = crate::config::parse_jsonc_str_strict(slice).ok()?;
    let object = value.as_object()?;
    if object.contains_key(key) {
        return None;
    }
    if text.as_bytes().get(span.end.checked_sub(1)?) != Some(&b'}') {
        return None;
    }
    let key = serde_json::to_string(key).ok()?;
    let insertion = format!(
        "{}\n  {key}: {new_value}",
        if object.is_empty() { "" } else { "," }
    );
    let position = span.end - 1;
    let mut output = String::with_capacity(text.len() + insertion.len());
    output.push_str(&text[..position]);
    output.push_str(&insertion);
    output.push_str(&text[position..]);
    Some(output)
}

struct Parser<'a> {
    text: &'a str,
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Parser<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text,
            bytes: text.as_bytes(),
            pos: 0,
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn bump(&mut self) -> Option<u8> {
        let byte = self.peek()?;
        self.pos += 1;
        Some(byte)
    }

    fn skip_ws(&mut self) {
        loop {
            while self.peek().is_some_and(|byte| byte.is_ascii_whitespace()) {
                self.pos += 1;
            }
            if self.bytes.get(self.pos..self.pos + 2) == Some(b"//") {
                self.pos += 2;
                while let Some(byte) = self.peek() {
                    self.pos += 1;
                    if byte == b'\n' {
                        break;
                    }
                }
                continue;
            }
            if self.bytes.get(self.pos..self.pos + 2) == Some(b"/*") {
                self.pos += 2;
                while self.pos + 1 < self.bytes.len() {
                    if &self.bytes[self.pos..self.pos + 2] == b"*/" {
                        self.pos += 2;
                        break;
                    }
                    self.pos += 1;
                }
                continue;
            }
            break;
        }
    }

    fn parse_string(&mut self) -> Option<String> {
        if self.peek() != Some(b'"') {
            return None;
        }
        let start = self.pos;
        self.pos += 1;
        while let Some(byte) = self.bump() {
            match byte {
                b'\\' => {
                    self.bump();
                }
                b'"' => {
                    let raw = &self.text[start..self.pos];
                    return serde_json::from_str::<String>(raw).ok();
                }
                _ => {}
            }
        }
        None
    }

    fn skip_string(&mut self) -> bool {
        if self.peek() != Some(b'"') {
            return false;
        }
        self.pos += 1;
        while let Some(byte) = self.bump() {
            match byte {
                b'\\' => {
                    self.bump();
                }
                b'"' => return true,
                _ => {}
            }
        }
        false
    }

    fn skip_value(&mut self) -> bool {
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

    fn skip_object(&mut self) -> bool {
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

    fn skip_array(&mut self) -> bool {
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

    fn find(&mut self, path: &[Segment]) -> Option<Range<usize>> {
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

    fn find_array_elements(&mut self) -> Option<Vec<Range<usize>>> {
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

#[cfg(test)]
mod tests;
