use super::super::truncate_line;
use console::strip_ansi_codes;

// Truncate line counts display width.
#[test]
fn truncate_line_counts_display_width() {
    let line = "秘密の距離秘密の距離";
    let out = truncate_line(line, 10);
    assert!(
        console::measure_text_width(&strip_ansi_codes(&out)) <= 10,
        "{out:?}"
    );
}
