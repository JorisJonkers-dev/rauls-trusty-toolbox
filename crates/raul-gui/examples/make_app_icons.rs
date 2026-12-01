// SPDX-License-Identifier: GPL-3.0-only
//! Writes the launcher icon's files under `packaging/icons/`: `raul.svg`, `raul-<size>.png`, `raul.ico` and
//! `raul.icns`, all from the one source in `raul_gui::app_icon`. Run it from `crates/raul-gui`:
//! `cargo run --locked --example make_app_icons`. `tests/app_icon_files.rs` fails when a committed file no longer
//! matches what this makes.

use raul_testkit as _;

use raul_gui::app_icon;
use std::path::Path;

fn png(side: u32) -> Vec<u8> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, side, side);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::High);
    let mut writer = encoder.write_header().expect("a PNG header");
    writer
        .write_image_data(&app_icon::rgba(side))
        .expect("the PNG data");
    writer.finish().expect("the PNG end");
    out
}

fn main() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../packaging/icons");
    std::fs::create_dir_all(&folder).expect("the icons folder");
    std::fs::write(folder.join("raul.svg"), app_icon::svg()).expect("raul.svg");
    let images: Vec<(u32, Vec<u8>)> = app_icon::SIZES.iter().map(|&s| (s, png(s))).collect();
    for (side, bytes) in &images {
        std::fs::write(folder.join(format!("raul-{side}.png")), bytes).expect("a PNG file");
    }
    let small: Vec<(u32, Vec<u8>)> = images.iter().filter(|(s, _)| *s <= 256).cloned().collect();
    std::fs::write(folder.join("raul.ico"), app_icon::ico(&small)).expect("raul.ico");
    std::fs::write(folder.join("raul.icns"), app_icon::icns(&images)).expect("raul.icns");
    println!("wrote the launcher icon to {}", folder.display());
}
