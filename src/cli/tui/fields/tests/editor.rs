use super::super::*;

// Editor supports cursor movement, UTF-8 deletion, undo/redo and paste.
#[test]
fn editor_cursor_editing_and_paste() {
    let mut editor = Editor::new(EditorTarget::Logo(LogoField::Color), "ab".to_string());
    editor.move_left();
    editor.insert_char('ñ');
    assert_eq!(editor.buffer, "añb");
    assert_eq!(editor.cursor, 2);
    editor.backspace();
    assert_eq!(editor.buffer, "ab");
    editor.undo();
    assert_eq!(editor.buffer, "añb");
    editor.redo();
    assert_eq!(editor.buffer, "ab");
    editor.end();
    editor.insert_str("line1\nline2");
    assert_eq!(editor.buffer, "abline1 line2");
    assert_eq!(editor.cursor, 13);
    editor.home();
    assert_eq!(editor.cursor, 0);
    editor.end();
    assert_eq!(editor.cursor, 13);
    editor.delete_word_back();
    assert_eq!(editor.buffer, "abline1 ");
    editor.home();
    editor.insert_char('X');
    assert_eq!(editor.buffer, "Xabline1 ");
    editor.kill_to_start();
    assert_eq!(editor.buffer, "abline1 ");
    assert_eq!(editor.cursor, 0);
    let display = editor.display("label", 30);
    assert!(display.contains('▏'));
}
