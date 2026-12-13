// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiBarChart.vue`: a bar chart of one value per item. The bars are as high as their value against the
//! highest. A bar with the warn tone is drawn in that tone and carries a mark above it; the selected bar is outlined.
//! Hovering a bar shows its tip; a click picks the item (a second click on the picked bar is the page's to read).
//! While a run goes on the bars come in one by one: an item says todo or now until its value is there.

use super::state;
use super::tokens::{self, Colors};
use super::types::Tone;
use eframe::egui::{self, Color32, CornerRadius, Stroke};

/// The height of the chart, the room over the bars included.
pub const HEIGHT: f32 = 96.0;
/// The room over the bars, for the marks.
pub const PAD_TOP: f32 = 14.0;
/// The gap between two bars.
pub const GAP: f32 = 3.0;
/// The least width of a bar.
pub const MIN_W: f32 = 3.0;
/// The height of a bar that is not measured yet.
pub const TODO_H: f32 = 3.0;
/// The side of the mark over a bar that needs a look, and how far over the bar its top is.
pub const MARK: (f32, f32) = (6.0, 10.0);
/// The opacity of a bar, of a marked bar, and of a bar at the low point of its pulse.
pub const OPACITY: (f32, f32, f32) = (0.7, 0.9, 0.3);
/// The width of the outline of the selected bar, and how far it stands off the bar.
pub const SELECTED: (f32, f32) = (2.0, 1.0);
/// The text size of the caption.
pub const CAPTION: f32 = 12.0;
/// How long a bar takes to reach a new height, in seconds.
const GROW: f32 = 0.3;
/// One pulse of a bar that is being measured, in seconds.
const PULSE: f64 = 1.0;

/// Where an item is while the values still come in (`state`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BarState {
    /// Not measured yet: a stub on the base line that cannot be picked.
    Todo,
    /// Being measured: it pulses.
    Now,
}

/// One bar (`BarItem`).
#[derive(Debug, Clone, PartialEq)]
pub struct BarItem {
    /// What a pick reports.
    pub id: String,
    /// Its value.
    pub value: f32,
    /// What a screen reader says for the bar.
    pub label: String,
    /// Its tooltip.
    pub tip: String,
    /// `tone`: warn marks the bar.
    pub tone: Option<Tone>,
    /// The picked bar.
    pub selected: bool,
    /// Where it is while the values still come in; a bar without a state is measured.
    pub state: Option<BarState>,
}

impl BarItem {
    /// A measured bar.
    pub fn new(
        id: impl Into<String>,
        value: f32,
        label: impl Into<String>,
        tip: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            value,
            label: label.into(),
            tip: tip.into(),
            tone: None,
            selected: false,
            state: None,
        }
    }

    /// With a tone: warn marks the bar.
    #[must_use]
    pub fn tone(mut self, tone: impl Into<Option<Tone>>) -> Self {
        self.tone = tone.into();
        self
    }

    /// The picked bar or not.
    #[must_use]
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// Where it is while the values still come in.
    #[must_use]
    pub fn state(mut self, state: impl Into<Option<BarState>>) -> Self {
        self.state = state.into();
        self
    }

    /// Whether the bar carries the mark of a bar that needs a look.
    fn marked(&self) -> bool {
        self.tone == Some(Tone::Warn)
    }

    /// The fill of the bar and how visible it is at rest.
    fn paint(&self, c: &Colors) -> (Color32, f32) {
        if self.state == Some(BarState::Todo) {
            (c.line, 1.0)
        } else if self.marked() {
            (c.warn, OPACITY.1)
        } else {
            (c.accent, OPACITY.0)
        }
    }
}

/// What a [`BarChart`] reports.
#[derive(Debug, Clone)]
pub struct BarChartOutput {
    /// The response of the row of bars.
    pub response: egui::Response,
    /// `@pick`: the id of the bar that was clicked.
    pub pick: Option<String>,
}

/// The bar chart (`UiBarChart`).
#[derive(Debug, Clone)]
#[must_use]
pub struct BarChart<'a> {
    items: &'a [BarItem],
    label: String,
    caption: bool,
}

/// The height of a bar of `value` in a chart whose highest value is `top`, as a share of the room: 2 % at least, so
/// every measured bar shows.
fn share(value: f32, top: f32) -> f32 {
    (value / top.max(1.0) * 100.0).round().max(2.0) / 100.0
}

impl<'a> BarChart<'a> {
    /// The chart of `items`, which assistive technology calls `label`.
    pub fn new(items: &'a [BarItem], label: impl Into<String>) -> Self {
        Self {
            items,
            label: label.into(),
            caption: false,
        }
    }

    /// `caption`: the label is also written under the bars, centred.
    pub fn caption(mut self, caption: bool) -> Self {
        self.caption = caption;
        self
    }

    /// The height of each bar in px: against the highest of all, measured or not, so a bar keeps its height while
    /// the others come in.
    fn heights(&self) -> Vec<f32> {
        let top = self.items.iter().map(|i| i.value).fold(1.0, f32::max);
        self.items
            .iter()
            .map(|item| {
                if item.state == Some(BarState::Todo) {
                    TODO_H
                } else {
                    share(item.value, top) * (HEIGHT - PAD_TOP)
                }
            })
            .collect()
    }

    /// Draws the chart and returns the bar that was picked.
    pub fn show(self, ui: &mut egui::Ui) -> BarChartOutput {
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            self.draw(ui)
        })
        .inner
    }

    fn draw(&self, ui: &mut egui::Ui) -> BarChartOutput {
        let c = tokens::colors(ui);
        let reduced = tokens::motion(ui).spin_pulses;
        let width = ui.available_width();
        let count = self.items.len().max(1) as f32;
        let bar_width = ((width - GAP * (count - 1.0)) / count).max(MIN_W);
        let heights = self.heights();
        let builder = egui::UiBuilder::new()
            .accessibility_role(egui::Role::List)
            .accessibility_label(self.label.clone());
        let mut pick = None;
        let row = ui.scope_builder(builder, |ui| {
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(width, HEIGHT), egui::Sense::hover());
            let base = response.id;
            let time = ui.input(|i| i.time);
            for (n, (item, target)) in self.items.iter().zip(&heights).enumerate() {
                let id = base.with(&item.id);
                let grow = if reduced { 0.0 } else { GROW };
                // A bar comes in at its own height: only a change of it glides.
                let height = ui.ctx().animate_value_with_time(id, *target, grow);
                let left = rect.left() + n as f32 * (bar_width + GAP);
                let bar = egui::Rect::from_min_max(
                    egui::pos2(left, rect.bottom() - height),
                    egui::pos2(left + bar_width, rect.bottom()),
                );
                let todo = item.state == Some(BarState::Todo);
                let sense = if todo {
                    egui::Sense::hover()
                } else {
                    egui::Sense::click()
                };
                let mut response = ui.interact(bar, id, sense);
                let (label, selected) = (item.label.clone(), item.selected);
                response.widget_info(|| {
                    egui::WidgetInfo::selected(egui::Role::ListItem, !todo, selected, &label)
                });
                if !item.tip.is_empty() {
                    response = response.on_hover_text(item.tip.clone());
                }
                if !todo {
                    response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
                }
                if response.clicked() {
                    pick = Some(item.id.clone());
                }
                let (fill, rest) = item.paint(&c);
                let looked = !todo && (response.hovered() || response.has_focus());
                let opacity = if looked || item.selected {
                    1.0
                } else if item.state == Some(BarState::Now) && !reduced {
                    ui.ctx().request_repaint();
                    // Down to the low point and back, once a second.
                    let wave = ((time / PULSE).fract() as f32 * std::f32::consts::TAU).cos();
                    OPACITY.2 + (rest - OPACITY.2) * (wave * 0.5 + 0.5)
                } else {
                    rest
                };
                let r = tokens::R_ROW as u8;
                let radius = CornerRadius {
                    nw: r,
                    ne: r,
                    sw: 0,
                    se: 0,
                };
                let painter = ui.painter();
                painter.rect_filled(bar, radius, tokens::faded(fill, opacity));
                if item.marked() && !todo {
                    let centre = egui::pos2(bar.center().x, bar.top() - MARK.1 + MARK.0 / 2.0);
                    painter.circle_filled(centre, MARK.0 / 2.0, tokens::faded(c.warn, opacity));
                }
                if item.selected {
                    painter.rect_stroke(
                        bar.expand(SELECTED.1),
                        radius,
                        Stroke::new(SELECTED.0, c.text),
                        egui::StrokeKind::Outside,
                    );
                } else if response.has_focus() {
                    painter.rect_stroke(
                        bar.expand(tokens::FOCUS_OFFSET),
                        radius,
                        Stroke::new(tokens::FOCUS_WIDTH, c.focus),
                        egui::StrokeKind::Outside,
                    );
                }
            }
            response
        });
        // The node of the list gets its place on the screen.
        row.response
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::List, true, &self.label));
        if self.caption {
            ui.add_space(tokens::GAP_M);
            let font = tokens::regular(ui, CAPTION);
            let galley = ui
                .painter()
                .layout_no_wrap(self.label.clone(), font, c.muted);
            let (rect, _) =
                ui.allocate_exact_size(egui::vec2(width, galley.size().y), egui::Sense::hover());
            ui.painter().galley(
                egui::pos2(rect.center().x - galley.size().x / 2.0, rect.top()),
                galley,
                c.muted,
            );
        }
        BarChartOutput {
            response: row.inner,
            pick,
        }
    }
}

crate::texts!(DEMO {
    DEMO_LABEL = "Load time per location";
    DEMO_PLACE = "Place";
    DEMO_SECONDS = "seconds";
    DEMO_RUNNING = "Load time per location, still measuring";
});

/// The bars of the gallery demo: `measured` of them have their value, the next is being measured.
fn demo_items(picked: Option<&str>, measured: usize) -> Vec<BarItem> {
    [2.3, 2.7, 2.1, 3.2, 1.8, 2.5, 3.0, 2.2, 2.9, 1.6]
        .into_iter()
        .enumerate()
        .map(|(i, seconds): (usize, f32)| {
            let id = format!("{DEMO_PLACE} {}", i + 1);
            let state = match i.cmp(&measured) {
                std::cmp::Ordering::Less => None,
                std::cmp::Ordering::Equal => Some(BarState::Now),
                std::cmp::Ordering::Greater => Some(BarState::Todo),
            };
            BarItem::new(
                id.clone(),
                seconds,
                format!("{id}, {seconds} {DEMO_SECONDS}"),
                format!("{id} \u{b7} {seconds} s"),
            )
            .tone((i == 1 || i == 6).then_some(Tone::Warn))
            .selected(picked == Some(id.as_str()))
            .state(state)
        })
        .collect()
}

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let id = ui.scope_id().with("bar-chart-demo");
    state::with(
        ui,
        id,
        || None::<String>,
        |ui, picked| {
            let items = demo_items(picked.as_deref(), 10);
            let out = BarChart::new(&items, DEMO_LABEL).caption(true).show(ui);
            if let Some(id) = out.pick {
                *picked = if picked.as_deref() == Some(id.as_str()) {
                    None
                } else {
                    Some(id)
                };
            }
            ui.add_space(tokens::GAP);
            let running = demo_items(None, 4);
            BarChart::new(&running, DEMO_RUNNING).show(ui);
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn colours() -> Colors {
        Colors::of(theme::Display::default())
    }

    #[test]
    fn a_bar_is_as_high_as_its_share_of_the_highest() {
        testing::assert_close(share(5.0, 10.0), 0.5);
        testing::assert_close(share(10.0, 10.0), 1.0);
        testing::assert_close(share(0.0, 10.0), 0.02);
        // A chart of small values is measured against 1 at least.
        testing::assert_close(share(0.5, 0.5), 0.5);
        let items = [
            BarItem::new("a", 2.0, "A", "a"),
            BarItem::new("b", 4.0, "B", "b"),
            BarItem::new("c", 8.0, "C", "c").state(BarState::Todo),
            BarItem::new("d", 1.0, "D", "d").state(BarState::Now),
        ];
        let heights = BarChart::new(&items, "Chart").heights();
        let room = HEIGHT - PAD_TOP;
        // The bar that is not measured yet still sets the scale.
        assert_eq!(heights, [0.25 * room, 0.5 * room, TODO_H, 0.13 * room]);
    }

    #[test]
    fn the_fill_follows_the_tone_and_the_state() {
        let c = colours();
        let bar = || BarItem::new("a", 1.0, "A", "a");
        assert_eq!(bar().paint(&c), (c.accent, OPACITY.0));
        assert_eq!(bar().tone(Tone::Warn).paint(&c), (c.warn, OPACITY.1));
        assert_eq!(bar().tone(Tone::Ok).paint(&c), (c.accent, OPACITY.0));
        assert_eq!(bar().state(BarState::Todo).paint(&c), (c.line, 1.0));
        assert_eq!(
            bar().tone(Tone::Warn).state(BarState::Todo).paint(&c),
            (c.line, 1.0)
        );
        assert_eq!(bar().state(BarState::Now).paint(&c), (c.accent, OPACITY.0));
        assert!(bar().tone(Tone::Warn).marked() && !bar().marked());
    }

    #[test]
    fn the_chart_is_a_list_of_bars_that_share_the_width() {
        let items = demo_items(Some("Place 3"), 10);
        let mut h = testing::harness(|ui| {
            BarChart::new(&items, "Load time").caption(true).show(ui);
        });
        h.run_steps(2);
        let list = testing::node(&h, egui::Role::List, "Load time").rect();
        testing::assert_close(list.height(), HEIGHT);
        let bars: Vec<_> = h.query_all_by_role(egui::Role::ListItem).collect();
        assert_eq!(bars.len(), 10);
        let width = (list.width() - 9.0 * GAP) / 10.0;
        for bar in &bars {
            testing::assert_close(bar.rect().width(), width);
            testing::assert_close(bar.rect().bottom(), list.bottom());
        }
        // The highest bar fills the room under the marks.
        let highest = testing::node(&h, egui::Role::ListItem, "Place 4, 3.2 seconds");
        testing::assert_close(highest.rect().height(), HEIGHT - PAD_TOP);
        let picked = testing::node(&h, egui::Role::ListItem, "Place 3, 2.1 seconds");
        assert_eq!(
            picked.accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::True)
        );
        assert_eq!(
            highest.accesskit_node().toggled(),
            Some(egui::accesskit::Toggled::False)
        );
        let c = colours();
        assert_eq!(testing::text_colour(&h, "Load time"), Some(c.muted));
        assert!(testing::rects(&h).iter().any(
            |r| r.stroke.color == c.text && (r.stroke.width - SELECTED.0).abs() < f32::EPSILON
        ));
        assert!(testing::painted(&h, tokens::faded(c.warn, OPACITY.1)));
        assert!(testing::painted(&h, tokens::faded(c.accent, OPACITY.0)));
        // The picked bar is fully visible.
        assert!(testing::painted(&h, c.accent));
    }

    #[test]
    fn a_click_picks_the_bar_and_a_bar_without_a_value_does_not_fire() {
        let items = demo_items(None, 2);
        let mut h = testing::harness_state(Vec::<String>::new(), |ui, picked| {
            let out = BarChart::new(&items, "Load time").show(ui);
            picked.extend(out.pick);
        });
        h.run_steps(2);
        testing::node(&h, egui::Role::ListItem, "Place 2, 2.7 seconds").click();
        h.run_steps(2);
        assert_eq!(*h.state(), ["Place 2"]);
        // Being measured: it can be picked. Not measured yet: a disabled stub.
        testing::node(&h, egui::Role::ListItem, "Place 3, 2.1 seconds").click();
        h.run_steps(2);
        assert_eq!(*h.state(), ["Place 2", "Place 3"]);
        let stub = testing::node(&h, egui::Role::ListItem, "Place 5, 1.8 seconds");
        assert!(stub.accesskit_node().is_disabled());
        testing::assert_close(stub.rect().height(), TODO_H);
        stub.click();
        h.run_steps(2);
        assert_eq!(h.state().len(), 2);
        // No caption was asked for.
        assert!(testing::text_colour(&h, "Load time").is_none());
        assert!(testing::painted(&h, colours().line));
    }

    #[test]
    fn a_bar_is_fully_visible_when_it_is_looked_at_and_glides_to_a_new_height() {
        let c = colours();
        let mut h = testing::harness_state(1.0_f32, |ui, value| {
            let items = [
                BarItem::new("a", *value, "A", "a"),
                BarItem::new("b", 4.0, "B", "b"),
            ];
            BarChart::new(&items, "Chart").show(ui);
        });
        h.run_steps(2);
        assert!(!testing::painted(&h, c.accent));
        let room = HEIGHT - PAD_TOP;
        let bar = testing::node(&h, egui::Role::ListItem, "A");
        testing::assert_close(bar.rect().height(), 0.25 * room);
        bar.hover();
        h.run_steps(2);
        assert!(testing::painted(&h, c.accent));
        testing::node(&h, egui::Role::ListItem, "A").focus();
        h.run_steps(2);
        assert!(testing::rects(&h).iter().any(|r| r.stroke.color == c.focus));
        *h.state_mut() = 4.0;
        h.run_steps(1);
        let growing = testing::node(&h, egui::Role::ListItem, "A").rect().height();
        assert!(growing < room, "{growing}");
        h.run_steps(60);
        let grown = testing::node(&h, egui::Role::ListItem, "A").rect().height();
        testing::assert_close(grown, room);
    }

    #[test]
    fn a_bar_being_measured_pulses_and_stands_still_with_reduced_motion() {
        let items = [BarItem::new("a", 1.0, "A", "a").state(BarState::Now)];
        let opacities = |display: theme::Display| -> Vec<u8> {
            let mut seen = Vec::new();
            let mut h = testing::harness_in(display, |ui| {
                BarChart::new(&items, "Chart").show(ui);
            });
            for _ in 0..8 {
                h.run_steps(1);
                // The bar is the one rectangle with a row's corner at the top and none at the bottom.
                seen.extend(
                    testing::rects(&h)
                        .iter()
                        .filter(|r| {
                            r.corner_radius.nw == tokens::R_ROW as u8 && r.corner_radius.sw == 0
                        })
                        .map(|r| r.fill.a()),
                );
            }
            seen
        };
        let moving = opacities(theme::Display::default());
        assert!(moving.iter().any(|a| *a != moving[0]), "{moving:?}");
        let still = opacities(theme::Display {
            reduce_motion: true,
            ..theme::Display::default()
        });
        assert!(still.iter().all(|a| *a == still[0]), "{still:?}");
    }

    #[test]
    fn the_demo_draws_and_a_second_click_clears_the_pick() {
        let mut h = testing::harness(demo);
        h.run_steps(2);
        let label = "Place 1, 2.3 seconds";
        // The same place is in both charts of the demo: the first is the one that keeps the pick.
        let toggled = |h: &egui_kittest::Harness<'_>| {
            h.get_all_by_role_and_label(egui::Role::ListItem, label)
                .next()
                .and_then(|n| n.accesskit_node().toggled())
        };
        assert_eq!(toggled(&h), Some(egui::accesskit::Toggled::False));
        for expected in [
            egui::accesskit::Toggled::True,
            egui::accesskit::Toggled::False,
        ] {
            h.get_all_by_role_and_label(egui::Role::ListItem, label)
                .next()
                .expect("the first bar")
                .click();
            h.run_steps(3);
            assert_eq!(toggled(&h), Some(expected));
        }
    }
}
