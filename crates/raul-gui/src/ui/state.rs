// SPDX-License-Identifier: GPL-3.0-only
//! What a component or a demo remembers between frames (Vue's `ref` inside a component): a value kept in egui's
//! memory under an id, gone when the window closes. What the page owns (a `v-model`) is never kept here: the page
//! passes it in as `&mut`.

use eframe::egui;
use std::any::Any;

/// The value kept under `id`, if any.
pub fn get<T: Any + Clone + Send + Sync>(ctx: &egui::Context, id: egui::Id) -> Option<T> {
    ctx.data(|d| d.get_temp::<T>(id))
}

/// Keeps `value` under `id`.
pub fn set<T: Any + Clone + Send + Sync>(ctx: &egui::Context, id: egui::Id, value: T) {
    ctx.data_mut(|d| d.insert_temp(id, value));
}

/// Runs `add` with the value kept under `id` (`init` the first time) and keeps what `add` leaves in it.
pub fn with<T: Any + Clone + Send + Sync, R>(
    ui: &mut egui::Ui,
    id: egui::Id,
    init: impl FnOnce() -> T,
    add: impl FnOnce(&mut egui::Ui, &mut T) -> R,
) -> R {
    let mut value = get::<T>(ui.ctx(), id).unwrap_or_else(init);
    let out = add(ui, &mut value);
    set(ui.ctx(), id, value);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing;

    #[test]
    fn a_value_is_kept_between_frames() {
        let mut seen = Vec::new();
        let mut h = testing::harness(|ui| {
            let id = egui::Id::unique("counter");
            seen.push(with(
                ui,
                id,
                || 10_u32,
                |_, n| {
                    *n += 1;
                    *n
                },
            ));
        });
        h.run_steps(2);
        drop(h);
        assert!(seen.len() >= 3, "{seen:?}");
        assert_eq!(seen[0], 11);
        assert!(seen.windows(2).all(|w| w[1] == w[0] + 1), "{seen:?}");
    }

    #[test]
    fn get_and_set_answer_for_one_id_and_type() {
        let ctx = egui::Context::default();
        let id = egui::Id::unique("x");
        assert_eq!(get::<bool>(&ctx, id), None);
        set(&ctx, id, true);
        assert_eq!(get::<bool>(&ctx, id), Some(true));
        assert_eq!(get::<u8>(&ctx, id), None);
    }
}
