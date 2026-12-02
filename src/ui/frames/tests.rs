use super::*;

// Split ascii frames empty without separator.
#[test]
fn test_split_ascii_frames_empty_without_separator() {
    let content = "line1\nline2\n";
    assert!(split_ascii_frames(content).is_empty());
}

// Split ascii frames separates blocks.
#[test]
fn test_split_ascii_frames_separates_blocks() {
    let content = "a\n===\nb\nc\n===\nd\n";
    let frames = split_ascii_frames(content);
    assert_eq!(frames.len(), 3);
    assert_eq!(frames[0], vec!["a"]);
    assert_eq!(frames[1], vec!["b", "c"]);
    assert_eq!(frames[2], vec!["d"]);
}

// Split ascii frames drops blank blocks.
#[test]
fn test_split_ascii_frames_drops_blank_blocks() {
    let content = "a\n===\n\n===\n  \nb\n";
    let frames = split_ascii_frames(content);
    assert_eq!(frames.len(), 2);
}
