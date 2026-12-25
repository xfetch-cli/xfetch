use super::super::*;
use image::{DynamicImage, RgbaImage};

// Transfer from config defaults to inline.
#[test]
fn transfer_from_config_defaults_to_inline() {
    assert_eq!(KittyTransfer::from_config(None), KittyTransfer::Inline);
    assert_eq!(
        KittyTransfer::from_config(Some("inline")),
        KittyTransfer::Inline
    );
    assert_eq!(
        KittyTransfer::from_config(Some("unknown")),
        KittyTransfer::Inline
    );
    assert_eq!(
        KittyTransfer::from_config(Some("file")),
        KittyTransfer::File
    );
}

// File transfer sends the encoded path.
#[test]
fn file_transfer_sends_the_encoded_path() {
    let img = DynamicImage::ImageRgba8(RgbaImage::new(2, 2));
    let sequence = String::from_utf8(kitty_file_sequence(
        Path::new("/tmp/xfetch-kitty-test.rgba"),
        &img,
        2,
        1,
    ))
    .unwrap();
    assert!(sequence.starts_with("\x1b_Gf=32,a=T,t=t,s=2,v=2,c=2,r=1;"));
    assert!(sequence.ends_with("\x1b\\"));
    assert!(!sequence.contains("\x1b[c"), "no DA1 query");
    assert!(!sequence.contains("\x1b[5n"), "no DSR query");

    let encoded = sequence
        .strip_prefix("\x1b_Gf=32,a=T,t=t,s=2,v=2,c=2,r=1;")
        .unwrap()
        .strip_suffix("\x1b\\")
        .unwrap();
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .unwrap();
    assert_eq!(decoded, b"/tmp/xfetch-kitty-test.rgba");
}

// File transfer falls back to inline when temp dir fails.
#[test]
fn file_transfer_falls_back_to_inline_when_temp_dir_fails() {
    let img = DynamicImage::ImageRgba8(RgbaImage::new(2, 2));
    let missing = std::env::temp_dir().join(format!("{}-missing", temp_file_name()));
    let mut out = Vec::new();
    write_file_transfer_in(&mut out, &img, 2, 1, &missing).unwrap();
    let out = String::from_utf8(out).unwrap();
    assert!(
        out.starts_with("\x1b_Gf=32,a=T,t=d,"),
        "inline fallback when the temp file cannot be created"
    );
}

// Temp file roundtrip uses private permissions.
#[test]
fn temp_file_roundtrip_uses_private_permissions() {
    let raw: Vec<u8> = (0..16).collect();
    let path = write_temp_rgba_in(&std::env::temp_dir(), &raw).unwrap();
    assert_eq!(fs::read(&path).unwrap(), raw);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
    fs::remove_file(path).unwrap();
}
