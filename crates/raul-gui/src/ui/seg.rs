// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiSeg.vue`: the segmented control, a short choice between two or three values, each with an
//! optional count. In a filter bar the count stands a little apart; in the list tools of a page bar the control is
//! a row of tabs, the chosen one underlined.

use super::context::{self, Place};
use super::state;
use super::tokens::{self, Colors};
use eframe::egui::{self, Color32, Stroke};

/// One choice of a segmented control (`[value, label, count?]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Opt {
    /// What the `v-model` holds when this choice is the chosen one.
    pub value: String,
    /// Its words.
    pub label: String,
    /// The count after the words.
    pub count: Option<u64>,
}

impl Opt {
    /// A choice without a count.
    pub fn new(value: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            label: label.into(),
            count: None,
        }
    }

    /// With a count after the words.
    #[must_use]
    pub fn count(mut self, count: u64) -> Self {
        self.count = Some(count);
        self
    }

    /// What assistive technology calls the choice: its words and its count.
    fn name(&self) -> String {
        match self.count {
            Some(count) => format!("{} {count}", self.label),
            None => self.label.clone(),
        }
    }
}

/// The gap between the choices, and the padding of the pill around them.
pub const GAP: f32 = 2.0;
/// The text size of a choice.
pub const FONT: f32 = 13.0;
/// The side padding of a tab in a page bar.
pub const TAB_PX: f32 = 12.0;
/// The height of the line under the chosen tab.
pub const TAB_LINE: f32 = 2.0;
/// The room before the count of a tab.
pub const TAB_COUNT_GAP: f32 = 6.0;

/// The sizes of the control in one place.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Look {
    /// A row of tabs (the page bar) in place of a pill.
    tabs: bool,
    height: f32,
    pad_x: f32,
    /// The padding of the pill around the choices.
    pad: f32,
    /// The room before a count, on top of the space after the words.
    count_gap: f32,
}

impl Look {
    fn of(place: Option<Place>) -> Look {
        match place {
            Some(Place::Pbar) => Look {
                tabs: true,
                height: tokens::H,
                pad_x: TAB_PX,
                pad: 0.0,
                count_gap: TAB_COUNT_GAP,
            },
            Some(Place::Fbar | Place::FbarCompact) => Look {
                count_gap: tokens::GAP_S,
                ..Look::of(None)
            },
            _ => Look {
                tabs: false,
                height: tokens::BTN_HS,
                pad_x: tokens::BTN_PX,
                pad: GAP,
                count_gap: 0.0,
            },
        }
    }

    /// The fill and the text colour of a choice.
    fn paint(self, c: &Colors, pressed: bool, hovered: bool) -> (Color32, Color32) {
        let fill = if pressed && !self.tabs {
            c.accent
        } else {
            Color32::TRANSPARENT
        };
        let colour = match (pressed, self.tabs) {
            (true, false) => c.on_accent,
            (true, true) => c.text,
            (false, _) => {
                if hovered {
                    c.text
                } else {
                    c.muted
                }
            }
        };
        (fill, colour)
    }
}

/// Tells assistive technology where a part is: a `Ui` that takes no focus has no bounds of its own.
fn bounds(ctx: &egui::Context, response: &egui::Response) {
    let rect = response.rect;
    ctx.accesskit_node_builder(response.id, |node| {
        node.set_bounds(egui::accesskit::Rect {
            x0: rect.min.x.into(),
            y0: rect.min.y.into(),
            x1: rect.max.x.into(),
            y1: rect.max.y.into(),
        });
    });
}

/// The segmented control (`UiSeg`).
#[derive(Debug)]
#[must_use]
pub struct Seg<'a> {
    value: &'a mut String,
    opts: Vec<Opt>,
    label: String,
    caption: Option<String>,
}

impl<'a> Seg<'a> {
    /// A control over the page's `value` (the `v-model`) with the choices `opts`, named `label` for assistive
    /// technology.
    pub fn new(
        value: &'a mut String,
        opts: impl IntoIterator<Item = Opt>,
        label: impl Into<String>,
    ) -> Self {
        Self {
            value,
            opts: opts.into_iter().collect(),
            label: label.into(),
            caption: None,
        }
    }

    /// `caption`: a muted line of words above the control, what the choice is for.
    pub fn caption(mut self, caption: impl Into<String>) -> Self {
        self.caption = Some(caption.into());
        self
    }

    /// Draws the control and returns its response: `changed()` is the `v-model` update.
    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        let Some(caption) = self.caption.clone() else {
            return self.draw(ui);
        };
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = tokens::GAP_S;
            let muted = tokens::colors(ui).muted;
            let words = egui::RichText::new(caption)
                .font(tokens::regular(ui, tokens::FS))
                .color(muted);
            ui.add(egui::Label::new(words).selectable(false));
            self.draw(ui)
        })
        .inner
    }

    fn draw(self, ui: &mut egui::Ui) -> egui::Response {
        let group = egui::UiBuilder::new()
            .accessibility_role(egui::Role::Group)
            .accessibility_label(self.label.clone());
        let scope = ui.scope_builder(group, |ui| self.draw_choices(ui));
        bounds(ui.ctx(), &scope.response);
        scope.inner
    }

    fn draw_choices(self, ui: &mut egui::Ui) -> egui::Response {
        let c = tokens::colors(ui);
        let look = Look::of(context::place(ui));
        let enabled = ui.is_enabled();
        let bold = tokens::semibold(ui, FONT);
        let space = ui
            .painter()
            .layout_no_wrap(
                " ".to_owned(),
                tokens::regular(ui, FONT),
                Color32::PLACEHOLDER,
            )
            .size()
            .x;
        // The words and the count of every choice, laid out in the weight its state gives it.
        let parts: Vec<_> = self
            .opts
            .iter()
            .map(|opt| {
                let font = if opt.value == *self.value {
                    bold.clone()
                } else {
                    tokens::regular(ui, FONT)
                };
                let words =
                    ui.painter()
                        .layout_no_wrap(opt.label.clone(), font, Color32::PLACEHOLDER);
                let count = opt.count.map(|n| {
                    ui.painter()
                        .layout_no_wrap(n.to_string(), bold.clone(), Color32::PLACEHOLDER)
                });
                let after = count
                    .as_ref()
                    .map_or(0.0, |g| space + look.count_gap + g.size().x);
                (words, count, after)
            })
            .collect();
        let widths: Vec<f32> = parts
            .iter()
            .map(|(words, _, after)| 2.0 * look.pad_x + words.size().x + after)
            .collect();
        let gaps = GAP * widths.len().saturating_sub(1) as f32;
        let size = egui::vec2(
            widths.iter().sum::<f32>() + gaps + 2.0 * look.pad,
            look.height + 2.0 * look.pad,
        );
        let (rect, mut response) = ui.allocate_exact_size(size, egui::Sense::hover());
        if !look.tabs && ui.is_rect_visible(rect) {
            ui.painter().rect_filled(rect, tokens::R_ROW, c.raise2);
            if c.high_contrast {
                ui.painter().rect_stroke(
                    rect,
                    tokens::R_ROW,
                    Stroke::new(1.0, c.line),
                    egui::StrokeKind::Inside,
                );
            }
        }
        let sense = if enabled {
            egui::Sense::click()
        } else {
            egui::Sense::hover()
        };
        let mut left = rect.left() + look.pad;
        let mut picked = None;
        for (n, ((words, count, after), width)) in parts.into_iter().zip(widths).enumerate() {
            let opt = &self.opts[n];
            let pressed = opt.value == *self.value;
            let body = egui::Rect::from_min_size(
                egui::pos2(left, rect.top() + look.pad),
                egui::vec2(width, look.height),
            );
            left = body.right() + GAP;
            let choice = ui.interact(body, response.id.with(n), sense);
            if choice.clicked() {
                picked = Some(opt.value.clone());
            }
            let name = opt.name();
            choice.widget_info(|| {
                egui::WidgetInfo::selected(egui::Role::Button, enabled, pressed, &name)
            });
            if ui.is_rect_visible(body) {
                let (fill, colour) = look.paint(&c, pressed, enabled && choice.hovered());
                let radius = if look.tabs { 0.0 } else { tokens::R_ROW };
                let painter = ui.painter();
                painter.rect_filled(body, radius, fill);
                if look.tabs && pressed {
                    let line = egui::Rect::from_min_max(
                        egui::pos2(body.left(), body.bottom() - TAB_LINE),
                        body.right_bottom(),
                    );
                    painter.rect_filled(line, 0.0, c.accent);
                }
                if choice.has_focus() {
                    painter.rect_stroke(
                        body.expand(tokens::FOCUS_OFFSET),
                        radius,
                        Stroke::new(tokens::FOCUS_WIDTH, c.focus),
                        egui::StrokeKind::Outside,
                    );
                }
                let mid = body.center().y;
                let x = body.left() + look.pad_x;
                let words_width = words.size().x;
                painter.galley(egui::pos2(x, mid - words.size().y / 2.0), words, colour);
                if let Some(count) = count {
                    let at = egui::pos2(
                        x + words_width + after - count.size().x,
                        mid - count.size().y / 2.0,
                    );
                    painter.galley(at, count, colour);
                }
            }
            if enabled {
                choice.on_hover_cursor(egui::CursorIcon::PointingHand);
            }
        }
        if let Some(value) = picked
            && value != *self.value
        {
            *self.value = value;
            response.mark_changed();
        }
        response
    }
}

crate::texts!(DEMO {
    DEMO_SHOW = "Show";
    DEMO_ALL = "All";
    DEMO_ENABLED = "Enabled";
    DEMO_DISABLED = "Disabled";
    DEMO_VIEW = "View";
    DEMO_LIST = "List";
    DEMO_GRID = "Grid";
    DEMO_CAPTION = "How the mods are shown";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let counted = || {
        [
            Opt::new("all", DEMO_ALL).count(15),
            Opt::new("on", DEMO_ENABLED).count(10),
            Opt::new("off", DEMO_DISABLED).count(5),
        ]
    };
    let id = ui.scope_id().with("seg-demo");
    state::with(
        ui,
        id,
        || ("all".to_owned(), "list".to_owned()),
        |ui, (show, view)| {
            Seg::new(show, counted(), DEMO_SHOW).show(ui);
            Seg::new(
                view,
                [Opt::new("list", DEMO_LIST), Opt::new("grid", DEMO_GRID)],
                DEMO_VIEW,
            )
            .caption(DEMO_CAPTION)
            .show(ui);
            for place in [Place::Fbar, Place::Pbar] {
                context::in_place(ui, place, |ui| {
                    Seg::new(show, counted(), DEMO_SHOW).show(ui);
                });
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui::accesskit::Toggled;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn opts() -> [Opt; 3] {
        [
            Opt::new("all", "All").count(15),
            Opt::new("on", "Enabled").count(10),
            Opt::new("off", "Disabled"),
        ]
    }

    fn colours() -> Colors {
        Colors::of(theme::Display::default())
    }

    #[test]
    fn a_choice_is_named_by_its_words_and_its_count() {
        assert_eq!(Opt::new("all", "All").name(), "All");
        assert_eq!(Opt::new("all", "All").count(15).name(), "All 15");
        assert_eq!(Opt::new("all", "All").count(0).count, Some(0));
    }

    #[test]
    fn a_click_chooses_and_the_tree_says_which_choice_is_pressed() {
        let mut h = testing::harness_state(("all".to_owned(), 0_u32), |ui, (value, changes)| {
            if Seg::new(value, opts(), "Show").show(ui).changed() {
                *changes += 1;
            }
        });
        assert!(
            h.query_by_role_and_label(egui::Role::Group, "Show")
                .is_some()
        );
        let pressed = |h: &egui_kittest::Harness<'_, (String, u32)>, label: &str| {
            testing::node(h, egui::Role::Button, label)
                .accesskit_node()
                .toggled()
        };
        assert_eq!(pressed(&h, "All 15"), Some(Toggled::True));
        assert_eq!(pressed(&h, "Enabled 10"), Some(Toggled::False));
        assert_eq!(pressed(&h, "Disabled"), Some(Toggled::False));
        h.get_by_role_and_label(egui::Role::Button, "Enabled 10")
            .click();
        h.run_steps(2);
        assert_eq!(*h.state(), ("on".to_owned(), 1));
        assert_eq!(pressed(&h, "Enabled 10"), Some(Toggled::True));
        assert_eq!(pressed(&h, "All 15"), Some(Toggled::False));
        // A click on the chosen one changes nothing.
        h.get_by_role_and_label(egui::Role::Button, "Enabled 10")
            .click();
        h.run_steps(2);
        assert_eq!(*h.state(), ("on".to_owned(), 1));
    }

    #[test]
    fn the_pill_and_its_choices_have_the_sizes_of_the_tokens() {
        let c = colours();
        let h = testing::harness(|ui| {
            let mut value = "all".to_owned();
            Seg::new(&mut value, opts(), "Show").show(ui);
        });
        let all = testing::node(&h, egui::Role::Button, "All 15").rect();
        let on = testing::node(&h, egui::Role::Button, "Enabled 10").rect();
        testing::assert_close(all.height(), tokens::BTN_HS);
        testing::assert_close(on.left() - all.right(), GAP);
        let pill = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.raise2)
            .expect("the pill");
        testing::assert_close(pill.rect.height(), tokens::BTN_HS + 2.0 * GAP);
        testing::assert_close(all.left() - pill.rect.left(), GAP);
        assert!(testing::painted(&h, c.accent), "the chosen one is filled");
        assert_eq!(testing::text_colour(&h, "All"), Some(c.on_accent));
        assert_eq!(testing::text_colour(&h, "15"), Some(c.on_accent));
        assert_eq!(testing::text_colour(&h, "Enabled"), Some(c.muted));
    }

    #[test]
    fn a_place_changes_the_look() {
        let plain = Look::of(None);
        assert_eq!(
            (
                plain.tabs,
                plain.height,
                plain.pad_x,
                plain.pad,
                plain.count_gap
            ),
            (false, tokens::BTN_HS, tokens::BTN_PX, GAP, 0.0)
        );
        assert_eq!(Look::of(Some(Place::Row)), plain);
        let fbar = Look::of(Some(Place::Fbar));
        assert_eq!(fbar.count_gap, tokens::GAP_S);
        assert_eq!(Look::of(Some(Place::FbarCompact)), fbar);
        assert_eq!(fbar.height, plain.height);
        let tabs = Look::of(Some(Place::Pbar));
        assert_eq!(
            (tabs.tabs, tabs.height, tabs.pad_x, tabs.pad, tabs.count_gap),
            (true, tokens::H, TAB_PX, 0.0, TAB_COUNT_GAP)
        );
        let c = colours();
        assert_eq!(plain.paint(&c, true, false), (c.accent, c.on_accent));
        assert_eq!(plain.paint(&c, false, true), (Color32::TRANSPARENT, c.text));
        assert_eq!(
            plain.paint(&c, false, false),
            (Color32::TRANSPARENT, c.muted)
        );
        assert_eq!(tabs.paint(&c, true, false), (Color32::TRANSPARENT, c.text));
        assert_eq!(
            tabs.paint(&c, false, false),
            (Color32::TRANSPARENT, c.muted)
        );
    }

    #[test]
    fn in_a_page_bar_the_choices_are_tabs_and_the_chosen_one_is_underlined() {
        let c = colours();
        let h = testing::harness(|ui| {
            context::in_place(ui, Place::Pbar, |ui| {
                let mut value = "on".to_owned();
                Seg::new(&mut value, opts(), "Show").show(ui);
            });
        });
        let on = testing::node(&h, egui::Role::Button, "Enabled 10").rect();
        testing::assert_close(on.height(), tokens::H);
        assert!(!testing::painted(&h, c.raise2), "no pill");
        let line = testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == c.accent)
            .expect("the line under the chosen tab");
        testing::assert_close(line.rect.height(), TAB_LINE);
        testing::assert_close(line.rect.width(), on.width());
        testing::assert_close(line.rect.bottom(), on.bottom());
        assert_eq!(testing::text_colour(&h, "Enabled"), Some(c.text));
    }

    #[test]
    fn in_a_filter_bar_the_count_stands_a_little_further_off() {
        let width = |place: Option<Place>| {
            let h = testing::harness(|ui| {
                context::in_place(ui, place, |ui| {
                    let mut value = "on".to_owned();
                    Seg::new(&mut value, opts(), "Show").show(ui);
                });
            });
            let (all, off) = (
                testing::node(&h, egui::Role::Button, "All 15")
                    .rect()
                    .width(),
                testing::node(&h, egui::Role::Button, "Disabled")
                    .rect()
                    .width(),
            );
            (all, off)
        };
        let (plain, bar) = (width(None), width(Some(Place::Fbar)));
        testing::assert_close(bar.0, plain.0 + tokens::GAP_S);
        testing::assert_close(bar.1, plain.1);
    }

    #[test]
    fn the_caption_stands_over_the_control() {
        let c = colours();
        let h = testing::harness(|ui| {
            let mut value = "all".to_owned();
            Seg::new(&mut value, opts(), "Show")
                .caption("What to show")
                .show(ui);
        });
        let caption = h.get_by_label("What to show").rect();
        let all = testing::node(&h, egui::Role::Button, "All 15").rect();
        assert!(caption.bottom() <= all.top(), "{caption:?} {all:?}");
        assert_eq!(testing::text_colour(&h, "What to show"), Some(c.muted));
    }

    #[test]
    fn the_keyboard_chooses_and_a_disabled_ui_does_not() {
        let mut h = testing::harness_state("all".to_owned(), |ui, value| {
            Seg::new(value, opts(), "Show").show(ui);
        });
        h.get_by_role_and_label(egui::Role::Button, "Disabled")
            .focus();
        h.run_steps(2);
        let c = colours();
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == c.focus));
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        assert_eq!(*h.state(), "off");
        let mut h = testing::harness_state("all".to_owned(), |ui, value| {
            ui.disable();
            Seg::new(value, opts(), "Show").show(ui);
        });
        let node = h.get_by_role_and_label(egui::Role::Button, "Disabled");
        assert!(node.accesskit_node().is_disabled());
        node.click();
        h.run_steps(2);
        assert_eq!(*h.state(), "all");
    }

    #[test]
    fn high_contrast_borders_the_pill() {
        let hc = theme::Display {
            high_contrast: true,
            ..theme::Display::default()
        };
        let h = testing::harness_in(hc, |ui| {
            let mut value = "all".to_owned();
            Seg::new(&mut value, opts(), "Show").show(ui);
        });
        let line = Colors::of(hc).line;
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == line));
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        assert_eq!(h.query_all_by_role(egui::Role::Group).count(), 4);
    }
}
