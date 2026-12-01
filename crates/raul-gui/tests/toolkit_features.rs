// SPDX-License-Identifier: GPL-3.0-only
//! The toolkit features the app cannot work without: with `default-features = false`, eframe leaves out the clipboard
//! and link opening, and copying text or "Copy details" then silently does nothing.

use raul_testkit as _;

#[test]
fn the_toolkit_keeps_the_clipboard_and_links() {
    let manifest = include_str!("../Cargo.toml");
    let eframe = manifest
        .lines()
        .find(|l| l.starts_with("eframe = {") && l.contains("version"))
        .expect("the workspace pins eframe");
    for feature in ["\"clipboard\"", "\"links\""] {
        assert!(eframe.contains(feature), "eframe lacks {feature}: {eframe}");
    }
}
