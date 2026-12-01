// SPDX-License-Identifier: GPL-3.0-only
//! The Gherkin features under `docs/redesign/features` (the redesign's specification, read from there and not copied),
//! each scenario run against the real app through `egui_kittest`. A scenario fails when the app does not do what its
//! feature says.
//!
//! `@wip` scenarios are not run unless `RAUL_FEATURES_WIP` is set: CI never runs them. Each one carries a comment in
//! its feature file that names the gap. A step with no definition fails the run (`fail_on_skipped`), so a scenario
//! cannot pass by being skipped.

mod common;
mod features {
    pub mod steps;
    pub mod world;
}

use cucumber::World as _;
use features::world::World;

/// The feature files, relative to this crate (crates/raul-gui).
const FEATURES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/redesign/features");

fn main() {
    let include_wip = std::env::var_os("RAUL_FEATURES_WIP").is_some();
    futures::executor::block_on(
        World::cucumber()
            .max_concurrent_scenarios(1)
            .fail_on_skipped()
            .filter_run_and_exit(FEATURES, move |_, _, scenario| {
                include_wip || !scenario.tags.iter().any(|t| t == "wip")
            }),
    );
}
