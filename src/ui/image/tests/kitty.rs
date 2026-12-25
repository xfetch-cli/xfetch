use super::super::*;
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
