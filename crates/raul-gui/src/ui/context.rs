// SPDX-License-Identifier: GPL-3.0-only
//! The port of `context.ts` and `internal/PlaceScope.vue`: where a component sits changes how it looks, but only the
//! parent knows where it sits. The parent provides that to the components it draws inside [`in_place`], and the
//! component turns it into a variant of its own with [`place`]; no parent styles the inside of a component it holds.
//!
//! Vue's `provide` and `inject` are [`provide`] and [`inject`] here: a value tagged on a child `Ui`, found again by
//! walking up the stack of the `Ui` a component draws in.

use eframe::egui;
use std::any::Any;

/// The places that draw their buttons, tags, fields and rows differently (`Place` in `context.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Place {
    /// `bar`: the floating action bar.
    Bar,
    /// `tabs`: the action of a tab row.
    Tabs,
    /// `notice`: the action of a notice.
    Notice,
    /// `nav`: the history buttons of the top bar.
    Nav,
    /// `row`: a list row.
    Row,
    /// `row-open`: an open list row and its detail.
    RowOpen,
    /// `group`: a group header.
    Group,
    /// `strip`: the chevrons of the chip strip.
    Strip,
    /// `empty`: the action of an empty picture.
    Empty,
    /// `task`: a task card.
    Task,
    /// `wiznav`: Back and Next of Setup.
    Wiznav,
    /// `dialog`: the buttons of a dialog.
    Dialog,
    /// `foot`: the buttons of the footer.
    Foot,
    /// `split`: the two halves of a split run button.
    Split,
    /// `sunk`: a sunk card.
    Sunk,
    /// `pbar`: the page bar.
    Pbar,
    /// `toast`: a toast.
    Toast,
    /// `grouped`: the rows of a group.
    Grouped,
    /// `panel`: the rows of a panel.
    Panel,
    /// `run`: the rows of a download run.
    Run,
    /// `jobs`: the rows of the job card.
    Jobs,
    /// `fbar`: the filter bar.
    Fbar,
    /// `fbar-compact`: the compact filter bar.
    FbarCompact,
    /// `gset`: a settings page.
    Gset,
    /// `setup`: a Setup step (rows apart by space, not lines).
    Setup,
    /// `page`: the scrolling area of the app.
    Page,
    /// `catcard`: the action slot of a catalog card.
    Catcard,
}

/// The two places that stay in force below a nested place, because everything inside them is drawn for them
/// (`Area` in `context.ts`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Area {
    /// The page: bars stick to the top, rows sit on the page.
    Page,
    /// A Setup step.
    Setup,
}

/// The tag a place is provided under.
const PLACE: &str = "raul-ui-place";

/// Vue's `provide`: `value` under `key` for everything `add` draws.
pub fn provide<T: Any + Send + Sync, R>(
    ui: &mut egui::Ui,
    key: &'static str,
    value: T,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    let info = egui::UiStackInfo::default().with_tag_value(key, value);
    ui.scope_builder(egui::UiBuilder::new().ui_stack_info(info), add)
        .inner
}

/// Vue's `inject`: the nearest value provided under `key` above `ui`, if any.
pub fn inject<T: Any + Send + Sync + Clone>(ui: &egui::Ui, key: &str) -> Option<T> {
    ui.stack()
        .iter()
        .find_map(|node| node.tags().get_downcast::<T>(key).cloned())
}

/// `providePlace`: the components `add` draws sit in `place`, or in no place at all with `None`.
pub fn in_place<R>(
    ui: &mut egui::Ui,
    place: impl Into<Option<Place>>,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    provide(ui, PLACE, place.into(), add)
}

/// The place `ui` sits in: the nearest one a parent provided (`inject(PLACE)`).
pub fn place(ui: &egui::Ui) -> Option<Place> {
    inject::<Option<Place>>(ui, PLACE).flatten()
}

/// `useArea`: the page or the Setup step `ui` sits in, however many places lie between.
pub fn area(ui: &egui::Ui) -> Option<Area> {
    ui.stack().iter().find_map(|node| {
        match node.tags().get_downcast::<Option<Place>>(PLACE).copied()? {
            Some(Place::Page) => Some(Area::Page),
            Some(Place::Setup) => Some(Area::Setup),
            _ => None,
        }
    })
}

/// `PlaceScope.vue`: draws nothing, it only tells the components in its slot where they sit. Used where one slot of a
/// component needs a scope and the rest of the component does not.
#[derive(Debug, Clone, Copy)]
#[must_use]
pub struct PlaceScope {
    place: Place,
}

impl PlaceScope {
    /// A scope whose slot sits in `place`.
    pub fn new(place: Place) -> Self {
        Self { place }
    }

    /// Draws the slot.
    pub fn show<R>(self, ui: &mut egui::Ui, slot: impl FnOnce(&mut egui::Ui) -> R) -> R {
        in_place(ui, self.place, slot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing;

    #[test]
    fn a_component_reads_the_nearest_place_and_none_clears_it() {
        let seen = testing::probe(|ui| {
            let outside = place(ui);
            let (row, nested, cleared, scoped) = in_place(ui, Place::Row, |ui| {
                let row = place(ui);
                let nested = ui.horizontal(|ui| place(ui)).inner;
                let cleared = in_place(ui, None, |ui| place(ui));
                let scoped = PlaceScope::new(Place::Dialog).show(ui, |ui| place(ui));
                (row, nested, cleared, scoped)
            });
            (outside, row, nested, cleared, scoped, place(ui))
        });
        assert_eq!(
            seen,
            (
                None,
                Some(Place::Row),
                Some(Place::Row),
                None,
                Some(Place::Dialog),
                None
            )
        );
    }

    #[test]
    fn the_area_stays_in_force_below_a_nested_place() {
        let seen = testing::probe(|ui| {
            let none = area(ui);
            let page = in_place(ui, Place::Page, |ui| {
                in_place(ui, Place::Panel, |ui| {
                    in_place(ui, Place::Row, |ui| (place(ui), area(ui)))
                })
            });
            let setup = in_place(ui, Place::Setup, |ui| in_place(ui, None, |ui| area(ui)));
            let row_only = in_place(ui, Place::Row, |ui| area(ui));
            (none, page, setup, row_only)
        });
        assert_eq!(
            seen,
            (
                None,
                (Some(Place::Row), Some(Area::Page)),
                Some(Area::Setup),
                None
            )
        );
    }

    #[test]
    fn any_value_can_be_provided_and_injected() {
        let seen = testing::probe(|ui| {
            let missing = inject::<u32>(ui, "n");
            let found = provide(ui, "n", 7_u32, |ui| {
                (inject::<u32>(ui, "n"), inject::<String>(ui, "n"))
            });
            (missing, found)
        });
        assert_eq!(seen, (None, (Some(7), None)));
    }
}
