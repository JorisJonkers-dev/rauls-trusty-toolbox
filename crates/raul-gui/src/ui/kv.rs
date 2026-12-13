// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiKv.vue`: a list of label and value pairs: the label muted on the left, the value on the right.
//! A value may be a list of lines (one under the other); a pair may say its value is a file name (code font).
//! The `value-<label>` slot, [`Kv::value`], replaces one value.

use super::row;
use super::tokens;
use eframe::egui;

/// The width of the label column.
pub const LABEL_W: f32 = 150.0;
/// The width of the label column in the detail of a row (`narrow`).
pub const LABEL_W_NARROW: f32 = 110.0;
/// The gap between two pairs.
pub const ROW_GAP: f32 = 6.0;
/// The gap between a label and its value.
pub const COL_GAP: f32 = 12.0;
/// The text size in rem.
pub const FONT_REM: f32 = 0.92;
/// A value in the code font is this much of the text size.
const MONO_EM: f32 = 0.9;

/// One pair (`KvItem`): a label, the lines of its value, and whether the value is a file name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KvItem {
    /// The label.
    pub label: String,
    /// The lines of the value, one under the other.
    pub value: Vec<String>,
    /// The value is a file name: the code font.
    pub mono: bool,
}

impl KvItem {
    /// A pair with a value of one line.
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: vec![value.into()],
            mono: false,
        }
    }

    /// A pair with a value of several lines.
    pub fn lines<S: Into<String>>(
        label: impl Into<String>,
        lines: impl IntoIterator<Item = S>,
    ) -> Self {
        Self {
            label: label.into(),
            value: lines.into_iter().map(Into::into).collect(),
            mono: false,
        }
    }

    /// The value is a file name or not.
    #[must_use]
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }
}

/// A slot that replaces one value.
type Slot<'a> = Box<dyn FnOnce(&mut egui::Ui) + 'a>;

/// The list of pairs (`UiKv`).
#[must_use]
pub struct Kv<'a> {
    items: Vec<KvItem>,
    narrow: bool,
    slots: Vec<(String, Slot<'a>)>,
}

impl<'a> Kv<'a> {
    /// The pairs `items`.
    pub fn new(items: impl Into<Vec<KvItem>>) -> Self {
        Self {
            items: items.into(),
            narrow: false,
            slots: Vec::new(),
        }
    }

    /// `narrow`: in the detail of a row the labels are narrower.
    pub fn narrow(mut self, narrow: bool) -> Self {
        self.narrow = narrow;
        self
    }

    /// The `value-<label>` slot: drawn in place of the value of the pair called `label`.
    pub fn value(
        mut self,
        label: impl Into<String>,
        slot: impl FnOnce(&mut egui::Ui) + 'a,
    ) -> Self {
        self.slots.push((label.into(), Box::new(slot)));
        self
    }

    /// Draws the pairs and returns the response of the list.
    pub fn show(mut self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let label_w = if self.narrow { LABEL_W_NARROW } else { LABEL_W };
        let size = tokens::rem(FONT_REM);
        let font = tokens::regular(ui, size);
        let code = tokens::mono(ui, MONO_EM * size);
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = ROW_GAP;
            let value_w = (ui.available_width() - label_w - COL_GAP).max(0.0);
            for item in std::mem::take(&mut self.items) {
                let top = ui.cursor().min;
                let label = row::wrapped(ui, &item.label, font.clone(), c.muted, label_w);
                let label_rect = egui::Rect::from_min_size(top, label.size());
                let value_at = egui::pos2(top.x + label_w + COL_GAP, top.y);
                let slot = self
                    .slots
                    .iter()
                    .position(|(name, _)| *name == item.label)
                    .map(|at| self.slots.swap_remove(at).1);
                let value_rect = if let Some(slot) = slot {
                    let room = egui::Rect::from_min_size(value_at, egui::vec2(value_w, 0.0));
                    let mut child = ui.new_child(
                        egui::UiBuilder::new()
                            .id_salt(&item.label)
                            .max_rect(room)
                            .layout(egui::Layout::top_down(egui::Align::Min)),
                    );
                    slot(&mut child);
                    child.min_rect()
                } else {
                    let text = item.value.join("\n");
                    let value_font = if item.mono {
                        code.clone()
                    } else {
                        font.clone()
                    };
                    let value = row::wrapped(ui, &text, value_font, c.text, value_w);
                    let rect = egui::Rect::from_min_size(value_at, value.size());
                    ui.painter().galley(value_at, value, c.text);
                    row::text_node(ui, rect, ui.scope_id().with(("value", &item.label)), &text);
                    rect
                };
                ui.painter().galley(top, label, c.muted);
                row::text_node(
                    ui,
                    label_rect,
                    ui.scope_id().with(("label", &item.label)),
                    &item.label,
                );
                let pair = egui::Rect::from_min_max(
                    top,
                    egui::pos2(
                        top.x + label_w + COL_GAP + value_w,
                        label_rect.bottom().max(value_rect.bottom()),
                    ),
                );
                ui.allocate_rect(pair, egui::Sense::hover());
            }
        })
        .response
    }
}

crate::texts!(DEMO {
    DEMO_VERSION = "Version";
    DEMO_VERSION_VALUE = "24";
    DEMO_SAVED = "Saved";
    DEMO_SAVED_VALUE = "3 days ago";
    DEMO_SIZE = "Size";
    DEMO_SIZE_VALUE = "12.4 GB";
    DEMO_PLUGINS = "Plugins";
    DEMO_PLUGIN_ONE = "One.esp";
    DEMO_PLUGIN_TWO = "Two.esm";
    DEMO_SOURCE = "Source";
    DEMO_SOURCE_VALUE = "Nexus Mods";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    Kv::new([
        KvItem::new(DEMO_VERSION, DEMO_VERSION_VALUE),
        KvItem::new(DEMO_SAVED, DEMO_SAVED_VALUE),
        KvItem::new(DEMO_SIZE, DEMO_SIZE_VALUE),
        KvItem::lines(DEMO_PLUGINS, [DEMO_PLUGIN_ONE, DEMO_PLUGIN_TWO]).mono(true),
    ])
    .show(ui);
    ui.add_space(tokens::GAP_L);
    Kv::new([
        KvItem::new(DEMO_VERSION, DEMO_VERSION_VALUE),
        KvItem::new(DEMO_SOURCE, ""),
    ])
    .narrow(true)
    .value(DEMO_SOURCE, |ui| {
        super::link::Link::new(DEMO_SOURCE_VALUE).show(ui);
    })
    .show(ui);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    #[test]
    fn a_pair_is_built_from_one_line_or_several() {
        let one = KvItem::new("Version", "24");
        assert_eq!((one.value.len(), one.mono), (1, false));
        let many = KvItem::lines("Plugins", ["One.esp", "Two.esm"]).mono(true);
        assert_eq!(many.value, ["One.esp", "Two.esm"]);
        assert!(many.mono);
    }

    #[test]
    fn the_labels_are_muted_on_the_left_and_the_values_start_after_the_label_column() {
        let c = tokens::Colors::of(theme::Display::default());
        let h = testing::harness(|ui| {
            Kv::new([
                KvItem::new("Version", "24"),
                KvItem::lines("Plugins", ["One.esp", "Two.esm"]).mono(true),
                KvItem::new("Size", "12.4 GB"),
            ])
            .show(ui);
        });
        let rect = |text: &str| h.get_by_role_and_label(egui::Role::Label, text).rect();
        testing::assert_close(
            rect("24").left() - rect("Version").left(),
            LABEL_W + COL_GAP,
        );
        let plugins = rect("One.esp\nTwo.esm");
        assert!(plugins.height() > 1.5 * rect("24").height(), "two lines");
        testing::assert_close(rect("Size").top() - plugins.bottom(), ROW_GAP);
        assert_eq!(testing::text_colour(&h, "Version"), Some(c.muted));
        assert_eq!(testing::text_colour(&h, "24"), Some(c.text));
    }

    #[test]
    fn narrow_labels_are_narrower_and_a_slot_replaces_its_value() {
        let h = testing::harness(|ui| {
            Kv::new([
                KvItem::new("Version", "24"),
                KvItem::new("Source", "hidden"),
            ])
            .narrow(true)
            .value("Source", |ui| {
                ui.label("From the slot");
            })
            .value("Nothing", |ui| {
                ui.label("Never drawn");
            })
            .show(ui);
        });
        let rect = |text: &str| h.get_by_label(text).rect();
        testing::assert_close(
            rect("24").left() - rect("Version").left(),
            LABEL_W_NARROW + COL_GAP,
        );
        testing::assert_close(rect("From the slot").left(), rect("24").left());
        assert!(rect("From the slot").top() >= rect("24").bottom());
        assert!(h.query_by_label("hidden").is_none());
        assert!(h.query_by_label("Never drawn").is_none());
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
    }
}
