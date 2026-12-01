// SPDX-License-Identifier: GPL-3.0-only
//! Steps of start.feature: the setup wizard, Home, Play, the top bar and Start setup again.

use super::super::world::World;
use cucumber::{given, then};

#[given("setup has not been finished")]
fn setup_not_finished(_w: &mut World) {
    // A window on a new world has not finished setup.
}

