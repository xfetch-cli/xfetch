use super::super::temp_path;
use std::path::Path;

// Temp path is hidden and next to the destination.
#[test]
fn temp_path_is_hidden_and_next_to_the_destination() {
    let dest = Path::new("/some/dir/xfetch-plugin-foo");
    let temp = temp_path(dest);
    assert_eq!(temp.parent(), dest.parent());
    let name = temp.file_name().expect("name").to_string_lossy();
    assert!(
        name.starts_with(".xfetch-plugin-foo.xfetch-tmp-"),
        "{}",
        name
    );
}
