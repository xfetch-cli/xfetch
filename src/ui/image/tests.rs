use super::*;
use image::{DynamicImage, RgbaImage};

// Cells match viuer downscale only behaviour.
#[test]
fn cells_match_viuer_downscale_only_behaviour() {
    assert_eq!(cells_for(10, 20, 20, None), (10, 10));
    assert_eq!(cells_for(120, 20, 20, None), (20, 1));
    assert_eq!(cells_for(10, 20, 20, Some(5)), (20, 5));
    assert_eq!(cells_for(120, 20, 20, Some(5)), (20, 5));
    assert_eq!(cells_for(1, 1, 20, None), (1, 1));
}

// Sequences are chunked and never probe the terminal.
#[test]
fn sequences_are_chunked_and_never_probe_the_terminal() {
    let img = DynamicImage::ImageRgba8(RgbaImage::new(100, 100));
    let out = kitty_sequences(&img, 40, 20);
    let out = String::from_utf8(out).unwrap();

    assert!(out.starts_with("\x1b_Gf=32,a=T,t=d,s=100,v=100,c=40,r=20,m=1;"));
    assert!(
        out.contains("\x1b_Gm=0;"),
        "last chunk terminates the transfer"
    );
    assert!(!out.contains("\x1b[c"), "no DA1 query");
    assert!(!out.contains("\x1b[5n"), "no DSR query");

    let payloads: Vec<&str> = out
        .split("\x1b\\")
        .filter(|part| part.contains('\x1b'))
        .collect();
    assert!(payloads.len() > 1, "large image is chunked");
    for part in payloads {
        let data = part.rsplit_once(';').unwrap().1;
        assert!(data.len() <= CHUNK_LEN, "chunk over protocol limit");
    }
}

// Small image single chunk is complete.
#[test]
fn small_image_single_chunk_is_complete() {
    let img = DynamicImage::ImageRgba8(RgbaImage::new(1, 1));
    let out = String::from_utf8(kitty_sequences(&img, 1, 1)).unwrap();
    assert!(out.contains("m=0;"));
    assert!(!out.contains("\x1b_Gm="), "no continuation chunk");
}

// Right offset moves cursor before the image.
#[test]
fn right_offset_moves_cursor_before_the_image() {
    let img = DynamicImage::ImageRgba8(RgbaImage::new(2, 2));
    let mut out = Vec::new();
    let size = print_kitty(&mut out, &img, 2, None, 7, KittyTransfer::Inline).unwrap();
    assert_eq!(size, (2, 1));
    let out = String::from_utf8(out).unwrap();
    assert!(
        out.starts_with("\x1b[7C\x1b_G"),
        "offset precedes the escape"
    );
}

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
