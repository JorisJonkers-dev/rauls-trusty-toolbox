// SPDX-License-Identifier: GPL-3.0-only
//! The install the setup Mods step runs for a Mod list: the Mods the list names, put in order into the profile.
//!
//! This is the seam the Collections work fills in. Until it lands, the install is `raul modlist install`, which puts
//! in the Mods whose archive is already in the downloads folder and leaves the rest. The download-aware install
//! (Premium downloads by itself, Free opens the pages) keeps this function's name and arguments.

use raul_ui_model::pages::settings::Command;
use raul_ui_model::pages::setup::list_install_command;

/// The command that puts the Mods of `list` into `instance`, in `profile` when given.
pub fn install_missing(list: &str, instance: &str, profile: Option<&str>) -> Command {
    list_install_command(list, instance, profile)
}
