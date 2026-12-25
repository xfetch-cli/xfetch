use super::super::{ConfiguredLogo, load};
use crate::config::Config;
use std::fs;

// Configured image paths are treated as images before decoding.
#[test]
fn image_path_is_selected_as_image() {
    let dir = std::env::temp_dir().join(format!("xfetch-tui-img-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("example.png");
    fs::write(&path, b"not-a-real-png").unwrap();
    let config = Config {
        logo_path: Some(path.display().to_string()),
        ..Config::default()
    };
    assert!(matches!(load(&config), Some(ConfiguredLogo::Image(_))));
    fs::remove_file(&path).unwrap();
    assert!(matches!(load(&config), Some(ConfiguredLogo::Missing(_))));
    let _ = fs::remove_dir_all(&dir);
}
