use super::*;

// Ans fitting pads to exact width.
#[test]
fn ans_fitting_pads_to_exact_width() {
    let line = "\x1b[31mred\x1b[0m";
    let fitted = fit_ansi(line, 6);
    assert_eq!(console::measure_text_width(&strip_ansi_codes(&fitted)), 6);
    assert!(fitted.contains("\x1b[31m"));
}

// Plain fitting truncates long text.
#[test]
fn plain_fitting_truncates_long_text() {
    assert_eq!(fit_plain("abcdef", 4), "a...");
}

// Preview height never panics on small terminals.
#[test]
fn preview_height_never_panics_on_small_terminals() {
    for height in 0..40 {
        let _ = preview_height(height);
        let _ = options_height(height);
    }
}
