// SPDX-License-Identifier: GPL-3.0-only
//! Reads the version of the engine linked into this build (nv-rs, the submodule's release manifest) into the
//! `NV_RS_VERSION` variable, so `raul engine status` and the System page name the engine that really runs when no
//! engine package is active (ADR-0026), not a label.

use std::path::Path;

fn main() {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../components/nv-rs/.release-please-manifest.json");
    println!("cargo:rerun-if-changed={}", manifest.display());
    let text = std::fs::read_to_string(&manifest).unwrap_or_else(|e| {
        panic!(
            "{} cannot be read ({e}); initialise the nv-rs submodule",
            manifest.display()
        )
    });
    let doc: serde_json::Value = serde_json::from_str(&text)
        .unwrap_or_else(|e| panic!("{} is not JSON: {e}", manifest.display()));
    let version = doc["."]
        .as_str()
        .unwrap_or_else(|| panic!("{} has no version for \".\"", manifest.display()));
    println!("cargo:rustc-env=NV_RS_VERSION={version}");
}
