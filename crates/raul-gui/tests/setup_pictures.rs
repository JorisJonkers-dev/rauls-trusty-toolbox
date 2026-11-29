// SPDX-License-Identifier: GPL-3.0-only
//! Every demo picture of the setup wizard (docs/design/screenshots 01 to 17, 87 and 88) maps to a snapshot fixture of
//! the wizard, or to a written reason why it has none. The snapshots themselves are compared on Linux CI
//! (`snapshots.rs` runs every fixture); this test keeps the map whole, so a state cannot lose its picture.

use raul_gui::pages;

/// Picture file, then the fixture that shows its state, or why there is none.
const MAP: &[(&str, Result<&str, &str>)] = &[
    ("01-wizard-1-welcome", Ok("welcome")),
    ("02-wizard-2-game-finding", Ok("game-looking")),
    ("03-wizard-2-game-found", Ok("game-found")),
    (
        "04-scenario-panel",
        Err("the demo's own scenario panel; the app has no scenarios"),
    ),
    ("05-wizard-2-game-notfound", Ok("game-not-found")),
    ("06-wizard-2-game-wrongfolder", Ok("game-wrong-folder")),
    ("07-wizard-3-storage", Ok("storage")),
    ("08-wizard-3-storage-low", Ok("storage-low")),
    ("09-wizard-4-engine", Ok("engine")),
    ("10-wizard-4-engine-installing", Ok("engine-working")),
    ("11-wizard-5-ttw", Ok("ttw-found")),
    ("12-wizard-5-ttw-installing", Ok("ttw-installing")),
    ("13-wizard-5-ttw-added", Ok("ttw-added")),
    ("14-wizard-6-profile", Ok("profile")),
    ("15-wizard-7-farview", Ok("lod")),
    ("16-wizard-7-farview-building", Ok("lod-building")),
    ("17-wizard-8-done", Ok("done")),
    (
        "87-reset-to-wizard",
        Err(
            "the demo's Reset button; the app's Run setup again is a Settings control tested in setup_journey.rs",
        ),
    ),
    (
        "88-home-skipped-ttw-later-far",
        Err("a Home state; it is the Home page's fixture, not the wizard's"),
    ),
];

/// States the demo has no picture for: each still has its own fixture and snapshot.
const EXTRA: &[&str] = &[
    "game-found-unknown-version",
    "game-no-dialog",
    "engine-failed",
    "engine-made",
    "ttw",
    "ttw-failed",
    "ttw-skipped",
    "ttw-no-space",
    "profile-empty",
    "profile-ttw-added",
    "profile-taken",
    "lod-failed",
    "lod-built",
    "lod-later",
    "done-skipped",
    "reading",
];

#[test]
fn every_demo_picture_of_the_wizard_maps_to_a_fixture_or_a_reason() {
    let names: Vec<&str> = pages::fixtures()
        .iter()
        .filter(|f| f.page.view().slug() == "setup")
        .map(|f| f.name)
        .collect();
    for (picture, target) in MAP {
        match target {
            Ok(name) => assert!(names.contains(name), "{picture}: no fixture {name}"),
            Err(reason) => assert!(!reason.is_empty(), "{picture} needs a reason"),
        }
        assert!(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../docs/design/screenshots")
                .join(format!("{picture}.png"))
                .is_file(),
            "{picture} is not a demo picture"
        );
    }
    for name in EXTRA {
        assert!(names.contains(name), "no fixture {name}");
    }
    for name in &names {
        let mapped = MAP.iter().any(|(_, t)| *t == Ok(*name)) || EXTRA.contains(name);
        assert!(mapped, "the fixture {name} is on no picture and in no list");
    }
}
