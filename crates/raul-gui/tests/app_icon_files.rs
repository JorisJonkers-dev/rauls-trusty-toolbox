// SPDX-License-Identifier: GPL-3.0-only
//! The launcher icon's committed files are what its one source makes, the window sets it at run time, and the
//! packager takes every file. `examples/make_app_icons.rs` rewrites the files.

use raul_testkit as _;

use raul_gui::app_icon;
use std::path::PathBuf;

fn icons() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../packaging/icons")
}

fn decode(bytes: &[u8]) -> (u32, u32, Vec<u8>) {
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = decoder.read_info().expect("a PNG");
    let mut buf = vec![0; reader.output_buffer_size().expect("a size")];
    let info = reader.next_frame(&mut buf).expect("a frame");
    assert_eq!(info.color_type, png::ColorType::Rgba);
    buf.truncate(info.buffer_size());
    (info.width, info.height, buf)
}

/// Whether two pictures agree to within 3 per channel on every pixel (the sine and cosine of two systems may differ in
/// the last bit, which can move an edge pixel by one).
fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.abs_diff(*y) <= 3)
}

#[test]
fn every_committed_png_is_what_the_source_draws_at_that_size() {
    for side in app_icon::SIZES {
        let bytes = std::fs::read(icons().join(format!("raul-{side}.png"))).expect("a PNG file");
        let (w, h, pixels) = decode(&bytes);
        assert_eq!((w, h), (side, side));
        assert!(
            same(&pixels, &app_icon::rgba(side)),
            "raul-{side}.png differs from the source: run `cargo run --example make_app_icons`"
        );
    }
}

#[test]
fn the_svg_is_written_from_the_same_path_data() {
    let svg = std::fs::read_to_string(icons().join("raul.svg")).expect("the SVG");
    assert_eq!(svg, app_icon::svg());
}

#[test]
fn the_ico_holds_each_png_up_to_256_and_the_icns_one_per_type() {
    let ico = std::fs::read(icons().join("raul.ico")).expect("the ICO");
    assert_eq!(&ico[..4], &[0, 0, 1, 0]);
    let count = usize::from(u16::from_le_bytes([ico[4], ico[5]]));
    let wanted: Vec<u32> = app_icon::SIZES.into_iter().filter(|s| *s <= 256).collect();
    assert_eq!(count, wanted.len());
    for (i, side) in wanted.iter().enumerate() {
        let entry = &ico[6 + 16 * i..6 + 16 * (i + 1)];
        assert_eq!(u32::from(entry[0]), side % 256, "the entry's width byte");
        let size = u32::from_le_bytes(entry[8..12].try_into().unwrap()) as usize;
        let at = u32::from_le_bytes(entry[12..16].try_into().unwrap()) as usize;
        let (w, _, pixels) = decode(&ico[at..at + size]);
        assert_eq!(w, *side);
        assert!(same(&pixels, &app_icon::rgba(*side)));
    }
    let icns = std::fs::read(icons().join("raul.icns")).expect("the ICNS");
    assert_eq!(&icns[..4], b"icns");
    assert_eq!(
        u32::from_be_bytes(icns[4..8].try_into().unwrap()) as usize,
        icns.len()
    );
    let mut at = 8;
    let mut seen = Vec::new();
    while at < icns.len() {
        let kind: [u8; 4] = icns[at..at + 4].try_into().unwrap();
        let len = u32::from_be_bytes(icns[at + 4..at + 8].try_into().unwrap()) as usize;
        let (w, _, pixels) = decode(&icns[at + 8..at + len]);
        assert_eq!(app_icon::icns_type(w), Some(kind));
        assert!(same(&pixels, &app_icon::rgba(w)));
        seen.push(w);
        at += len;
    }
    assert_eq!(seen, [16, 32, 64, 128, 256, 512]);
}

#[test]
fn the_window_opens_with_the_icon_and_the_packager_lists_every_file() {
    let options = raul_gui::native_options();
    let icon = options.viewport.icon.expect("the window has an icon");
    assert_eq!((icon.width, icon.height), (256, 256));
    assert_eq!(icon.rgba, app_icon::rgba(256));
    assert!(
        icon.rgba.as_chunks::<4>().0.iter().any(|p| p[3] == 255),
        "it is drawn"
    );
    let packager = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../raul-cli/Cargo.toml"),
    )
    .expect("the packager configuration");
    for side in app_icon::SIZES {
        assert!(packager.contains(&format!("packaging/icons/raul-{side}.png")));
    }
    assert!(packager.contains("packaging/icons/raul.ico"));
    assert!(packager.contains("packaging/icons/raul.icns"));
    assert!(
        !icons().join("raul.png").exists(),
        "the old placeholder is gone"
    );
}
