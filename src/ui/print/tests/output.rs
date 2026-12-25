use super::super::output::right_columns;

// Text and logo fill the terminal width.
#[test]
fn text_and_logo_fill_the_terminal_width() {
    for (term, logo, gap) in [
        (80, 5, 6),
        (80, 20, 6),
        (120, 5, 6),
        (40, 20, 6),
        (80, 20, 14),
        (80, 40, 6),
    ] {
        let (content, spacer) = right_columns(term, logo, gap);
        assert_eq!(
            content + spacer + logo,
            term,
            "term={term} logo={logo} gap={gap}"
        );
        assert_eq!(spacer, gap, "the gap must sit between text and logo");
    }
}

// Oversized logo does not underflow.
#[test]
fn oversized_logo_does_not_underflow() {
    let (content, spacer) = right_columns(10, 12, 6);
    assert_eq!(content, 0);
    assert_eq!(spacer, 0);
}
