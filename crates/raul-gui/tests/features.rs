// SPDX-License-Identifier: GPL-3.0-only
//! The Gherkin features under `docs/redesign/features` (the redesign's specification, read from there and not copied),
//! each scenario run against the real app through `egui_kittest`. A scenario fails when the app does not do what its
//! feature says.
//!
//! `@wip` scenarios are not run unless `RAUL_FEATURES_WIP` is set: CI never runs them. Each one carries a comment in
//! its feature file that names the gap. A step with no definition fails the run (`fail_on_skipped`), so a scenario
//! cannot pass by being skipped.

use raul_testkit as _;

mod common;
mod features {
    pub mod steps;
    pub mod world;
}

use cucumber::World as _;
use features::world::World;

/// The feature files, relative to this crate (crates/raul-gui).
const FEATURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/redesign/features");

/// The feature files whose steps are written. A file joins this list in the pull request that writes its steps, so a
/// feature without steps never runs (and never fails) in CI. The rest are listed in the pull request that adds them.
const WIRED: &[&str] = &["start.feature"];

fn main() {
    // nextest asks every test binary for its list. This one is not libtest: it lists no tests, and CI runs it in its own
    // step (`cargo test --test features`, .github/workflows/gui.yml).
    if std::env::args().any(|a| a == "--list") {
        return;
    }
    let include_wip = std::env::var_os("RAUL_FEATURES_WIP").is_some();
    futures::executor::block_on(
        World::cucumber()
            .max_concurrent_scenarios(1)
            .fail_on_skipped()
            .filter_run_and_exit(FEATURES, move |feature, _, scenario| {
                let wired = feature
                    .path
                    .as_ref()
                    .is_some_and(|p| WIRED.iter().any(|w| p.ends_with(w)));
                wired && (include_wip || !scenario.tags.iter().any(|t| t == "wip"))
            }),
    );
}
