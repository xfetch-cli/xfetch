use super::size;

#[test]
fn size_returns_positive_dimensions_when_available() {
    if let Some((width, height)) = size() {
        assert!(width > 0 && height > 0);
    }
}
