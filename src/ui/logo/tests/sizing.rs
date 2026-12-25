use super::super::*;

// Printed width matches viuer downscale only behaviour.
#[test]
fn printed_width_matches_viuer_downscale_only_behaviour() {
    assert_eq!(printed_image_width(10, 20, None), 10);
    assert_eq!(printed_image_width(120, 20, None), 20);
    assert_eq!(printed_image_width(10, 20, Some(5)), 20);
    assert_eq!(printed_image_width(120, 20, Some(5)), 20);
}

// Right layout uses the printed width for the offset.
#[test]
fn right_layout_uses_the_printed_width_for_the_offset() {
    let term_width = 80usize;
    let printed = printed_image_width(10, 20, None) as usize;
    let image_x = term_width.saturating_sub(printed);
    assert_eq!(image_x + printed, term_width);
    assert_eq!(image_x, 70);
}
