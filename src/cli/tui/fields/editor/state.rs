use super::super::EditorTarget;

#[derive(Debug, Clone)]
pub(crate) struct Editor {
    pub target: EditorTarget,
    pub buffer: String,
    pub cursor: usize,
    pub(super) undo: Vec<(String, usize)>,
    pub(super) redo: Vec<(String, usize)>,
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

    pub(super) fn byte_index(&self, char_index: usize) -> usize {
        self.buffer
            .char_indices()
            .nth(char_index)
            .map(|(byte, _)| byte)
            .unwrap_or(self.buffer.len())
    }
}
