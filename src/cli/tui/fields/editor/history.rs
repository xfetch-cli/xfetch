use super::state::Editor;

impl Editor {
    pub(super) fn remember(&mut self) {
        self.undo.push((self.buffer.clone(), self.cursor));
        if self.undo.len() > 64 {
            self.undo.remove(0);
        }
        self.redo.clear();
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
}
