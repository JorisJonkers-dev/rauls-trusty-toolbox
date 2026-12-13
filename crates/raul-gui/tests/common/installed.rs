// SPDX-License-Identifier: GPL-3.0-only
//! How a test uses the Installed page the way a person does: press the ⋮ menu of a Mod or a group, undo from the bar's menu. The names are the ones the page's components give (a row is a button named for
//! the Mod, its switch "{name} enabled", its menu button "{name} options").

use eframe::egui::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

/// Presses the ⋮ button of `name` (a Mod or a group) and picks `item` from its menu.
pub fn pick<S>(h: &mut Harness<'_, S>, name: &str, item: &str) {
    h.get_by_label(&format!("{name} options")).click();
    h.run_steps(3);
    h.get_by_role_and_label(Role::MenuItem, item).click();
    h.run_steps(4);
}

/// Presses the ⋮ menu of the page bar and picks Undo.
pub fn undo<S>(h: &mut Harness<'_, S>) {
    h.get_by_label("More actions").click();
    h.run_steps(3);
    h.get_by_role_and_label(Role::MenuItem, "Undo").click();
    h.run_steps(4);
}

