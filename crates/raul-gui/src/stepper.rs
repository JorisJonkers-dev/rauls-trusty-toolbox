// SPDX-License-Identifier: GPL-3.0-only
//! The numbered step bar of the flows (`.steps` in `docs/design/demo/index.html`): a card with one numbered circle
//! per step, the step's name beside it and a rail joining the steps. The setup wizard and the TTW flow share it.

use crate::layout;
use crate::theme::{self, Tokens};
use eframe::egui::{self, Color32, Pos2, Stroke};

/// Diameter of a step's circle.
const CIRCLE: f32 = layout::STEP_CIRCLE;
/// Space between a circle and its name.
const GAP: f32 = layout::STEP_GAP;
/// Space between a step and the rail beside it.
const RAIL_GAP: f32 = layout::STEP_RAIL_GAP;
/// The shortest rail worth drawing; when the steps do not fit with it, only the current step shows its name.
const MIN_RAIL: f32 = 12.0;

/// Space between a node's bottom and its name.
const LABEL_GAP: f32 = 6.0;
/// Room kept free on each side of a name inside its column.
const LABEL_PAD: f32 = 2.0;
/// Thickness of a connector.
const RAIL: f32 = 4.0;
/// Name size as a share of the base text size (`.wstp .lb` at .8rem).
const LABEL: f32 = 0.8;
/// The smallest share of the name size a long name shrinks to before it is clipped.
const MIN_LABEL_SCALE: f32 = 0.7;

/// The number on a failed step (`.stp .s.bad .n` `#1a0b0b`).
const ON_ERR: Color32 = Color32::from_rgb(0x1a, 0x0b, 0x0b);

/// How the steps are laid out in a bar of a given width.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Plan {
    /// Whether every step shows its name; otherwise only the current one does.
    pub all_names: bool,
    /// The length of each rail between two steps.
    pub rail: f32,
}

/// Works out the layout for steps whose names are `names` wide, with `current` the step shown, in `available` width.
#[must_use]
pub fn plan(names: &[f32], current: usize, available: f32) -> Plan {
    let rails = names.len().saturating_sub(1);
    let sum = |only_current: bool| -> f32 {
        names
            .iter()
            .enumerate()
            .map(|(i, w)| {
                if only_current && i != current {
                    CIRCLE
                } else {
                    CIRCLE + GAP + w
                }
            })
            .sum()
    };
    let rail_for = |used: f32| -> f32 {
        if rails == 0 {
            0.0
        } else {
            #[allow(clippy::cast_precision_loss)]
            let free = (available - used) / rails as f32 - 2.0 * RAIL_GAP;
            free.max(0.0)
        }
    };
    let all = rail_for(sum(false));
    if all >= MIN_RAIL {
        Plan {
            all_names: true,
            rail: all,
        }
    } else {
        Plan {
            all_names: false,
            rail: rail_for(sum(true)),
        }
    }
}

fn check(p: &egui::Painter, centre: Pos2, colour: Color32) {
    crate::icons::paint(
        p,
        egui::Rect::from_center_size(centre, egui::vec2(16.0, 16.0)),
        crate::icons::Icon::Check,
        colour,
    );
}

/// Like [`stepper_with_status`], with the steps in `failed` (0 based) drawn as the demo's `.s.bad`: a red disc with
/// a dark number, and the current ring when it is also the step shown.
#[allow(clippy::too_many_lines, clippy::too_many_arguments)]
pub fn stepper_failed(
    ui: &mut egui::Ui,
    t: &Tokens,
    names: &[&str],
    status: &[&str],
    failed: &[usize],
    current: usize,
    all_done: bool,
) {
    let base = theme::base(ui.ctx());
    let semibold = egui::FontFamily::Name(theme::SEMIBOLD.into());
    egui::Frame::new()
        .fill(t.raise.color())
        .corner_radius(layout::STEP_BAR_RADIUS)
        .inner_margin(egui::Margin::symmetric(
            crate::widgets::pts(layout::STEP_BAR_PADDING_X),
            crate::widgets::pts(layout::STEP_BAR_PADDING_Y),
        ))
        .outer_margin(egui::Margin {
            bottom: crate::widgets::pts(layout::STEP_BAR_GAP),
            ..egui::Margin::ZERO
        })
        .show(ui, |ui| {
            let width = ui.available_width();
            let galleys: Vec<_> = names
                .iter()
                .map(|n| {
                    // `.stp .lb b`: every name is semibold and in the text colour, the later ones too.
                    let font = egui::FontId::new(base, semibold.clone());
                    ui.painter()
                        .layout_no_wrap((*n).to_owned(), font, t.text.color())
                })
                .collect();
            let notes: Vec<_> = status
                .iter()
                .map(|n| {
                    ui.painter().layout_no_wrap(
                        (*n).to_owned(),
                        egui::FontId::proportional(base * 0.9),
                        t.muted.color(),
                    )
                })
                .collect();
            let widths: Vec<f32> = galleys
                .iter()
                .enumerate()
                .map(|(i, g)| g.size().x.max(notes.get(i).map_or(0.0, |n| n.size().x)))
                .collect();
            let text_height = galleys
                .iter()
                .enumerate()
                .map(|(i, g)| g.size().y + notes.get(i).map_or(0.0, |n| n.size().y))
                .fold(0.0_f32, f32::max);
            let plan = plan(&widths, current, width);
            let (rect, response) = ui.allocate_exact_size(
                egui::vec2(width, CIRCLE.max(text_height)),
                egui::Sense::hover(),
            );
            response.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Label,
                    true,
                    names.get(current).copied().unwrap_or_default(),
                )
            });
            let p = ui.painter();
            let mut x = rect.left();
            for (i, galley) in galleys.into_iter().enumerate() {
                let done = i < current || all_done;
                let here = i == current && !all_done;
                let centre = egui::pos2(x + CIRCLE / 2.0, rect.center().y);
                let bad = failed.contains(&i) && !done;
                let fill = if bad { t.err } else { t.raise2 };
                if here {
                    p.circle(
                        centre,
                        CIRCLE / 2.0 - 1.0,
                        fill.color(),
                        Stroke::new(2.0, t.accent.color()),
                    );
                } else if done {
                    p.circle_filled(centre, CIRCLE / 2.0, t.accent.color());
                } else {
                    p.circle_filled(centre, CIRCLE / 2.0, fill.color());
                }
                if done {
                    check(p, centre, t.on_accent.color());
                } else {
                    let number = p.layout_no_wrap(
                        (i + 1).to_string(),
                        egui::FontId::new(base * 0.9, semibold.clone()),
                        if bad {
                            ON_ERR
                        } else if here {
                            t.accent.color()
                        } else {
                            t.muted.color()
                        },
                    );
                    p.galley(centre - number.size() / 2.0, number, t.muted.color());
                }
                x += CIRCLE;
                if plan.all_names || here {
                    x += GAP;
                    let note = notes.get(i);
                    let block = galley.size().y + note.map_or(0.0, |n| n.size().y);
                    let top = egui::pos2(x, rect.center().y - block / 2.0);
                    let below = top.y + galley.size().y;
                    x += widths[i];
                    p.galley(top, galley, t.text.color());
                    if let Some(note) = note {
                        p.galley(egui::pos2(top.x, below), note.clone(), t.muted.color());
                    }
                }
                if i + 1 < names.len() {
                    x += RAIL_GAP;
                    let line = egui::Rect::from_min_size(
                        egui::pos2(x, rect.center().y - 2.0),
                        egui::vec2(plan.rail, 4.0),
                    );
                    let colour = if done { t.accent } else { t.raise2 };
                    p.rect_filled(line, 2.0, colour.color());
                    x += plan.rail + RAIL_GAP;
                }
            }
        });
}

/// The setup wizard's step bar (`.stp.wstp` in the demo): one equal column per step, the step's number (or a check
/// once it is done) on a node, its name centred under the node, and a connector between the node centres. `names`
/// are the steps the wizard shows (Welcome is not one of them) and `current` is the one shown, 0 based. A name that
/// would not fit its column is drawn smaller, down to 70 per cent, so no name is cut.
#[allow(clippy::too_many_lines)]
pub fn setup_bar(ui: &mut egui::Ui, t: &Tokens, names: &[&str], current: usize) {
    let base = theme::base(ui.ctx());
    let semibold = egui::FontFamily::Name(theme::SEMIBOLD.into());
    egui::Frame::new()
        .fill(t.raise.color())
        .corner_radius(layout::STEP_BAR_RADIUS)
        .inner_margin(egui::Margin::symmetric(
            crate::widgets::pts(layout::STEP_BAR_PADDING_X),
            crate::widgets::pts(layout::STEP_BAR_PADDING_Y),
        ))
        .outer_margin(egui::Margin {
            bottom: crate::widgets::pts(layout::STEP_BAR_GAP),
            ..egui::Margin::ZERO
        })
        .show(ui, |ui| {
            let width = ui.available_width();
            #[allow(clippy::cast_precision_loss)]
            let column = width / names.len().max(1) as f32;
            let label_width = (column - 2.0 * LABEL_PAD).max(0.0);
            let galleys_at = |ui: &egui::Ui, scale: f32| -> Vec<std::sync::Arc<egui::Galley>> {
                names
                    .iter()
                    .enumerate()
                    .map(|(i, n)| {
                        let (font, colour) = if i == current {
                            (
                                egui::FontId::new(base * LABEL * scale, semibold.clone()),
                                t.text.color(),
                            )
                        } else {
                            (
                                egui::FontId::proportional(base * LABEL * scale),
                                t.muted.color(),
                            )
                        };
                        ui.painter().layout_no_wrap((*n).to_owned(), font, colour)
                    })
                    .collect()
            };
            let mut scale = 1.0_f32;
            let mut galleys = galleys_at(ui, scale);
            // The bar keeps the height of the unshrunk names, so shrinking one does not move the cards under it.
            let natural = galleys.iter().map(|g| g.size().y).fold(0.0_f32, f32::max);
            for _ in 0..2 {
                let widest = galleys.iter().map(|g| g.size().x).fold(0.0_f32, f32::max);
                if widest <= label_width || widest <= 0.0 {
                    break;
                }
                scale = (scale * label_width / widest * 0.98).max(MIN_LABEL_SCALE);
                galleys = galleys_at(ui, scale);
            }
            let label_height = natural;
            let (rect, response) = ui.allocate_exact_size(
                egui::vec2(width, CIRCLE + LABEL_GAP + label_height),
                egui::Sense::hover(),
            );
            response.widget_info(|| {
                egui::WidgetInfo::labeled(
                    egui::Role::Label,
                    true,
                    format!(
                        "Setup steps, step {} of {}: {}",
                        current + 1,
                        names.len(),
                        names.get(current).copied().unwrap_or_default()
                    ),
                )
            });
            let p = ui.painter();
            let centre_y = rect.top() + CIRCLE / 2.0;
            #[allow(clippy::cast_precision_loss)]
            let centre_x = |i: usize| rect.left() + column * (i as f32 + 0.5);
            // The connectors run between the node centres, under the nodes; the one after a done step is accent.
            for i in 0..names.len().saturating_sub(1) {
                let colour = if i < current { t.accent } else { t.raise2 };
                let line = egui::Rect::from_min_max(
                    egui::pos2(centre_x(i), centre_y - RAIL / 2.0),
                    egui::pos2(centre_x(i + 1), centre_y + RAIL / 2.0),
                );
                p.rect_filled(line, RAIL / 2.0, colour.color());
            }
            for (i, galley) in galleys.into_iter().enumerate() {
                let centre = egui::pos2(centre_x(i), centre_y);
                let done = i < current;
                let here = i == current;
                if done {
                    p.circle_filled(centre, CIRCLE / 2.0, t.accent.color());
                    check(p, centre, t.on_accent.color());
                } else {
                    if here {
                        p.circle(
                            centre,
                            CIRCLE / 2.0 - 1.0,
                            t.raise.color(),
                            Stroke::new(2.0, t.accent.color()),
                        );
                    } else {
                        p.circle_filled(centre, CIRCLE / 2.0, t.raise2.color());
                    }
                    let number = p.layout_no_wrap(
                        (i + 1).to_string(),
                        egui::FontId::new(base * 0.85, semibold.clone()),
                        if here {
                            t.accent.color()
                        } else {
                            t.muted.color()
                        },
                    );
                    p.galley(centre - number.size() / 2.0, number, t.muted.color());
                }
                let top = egui::pos2(
                    centre.x - galley.size().x / 2.0,
                    rect.top() + CIRCLE + LABEL_GAP,
                );
                p.galley(top, galley, t.text.color());
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_rails_share_what_the_names_leave() {
        let p = plan(&[50.0, 50.0, 50.0], 0, 600.0);
        assert!(p.all_names);
        // 3 x (28 + 10 + 50) = 264 used; 336 left over two rails, less 16 for each rail's two gaps.
        assert!((p.rail - (168.0 - 16.0)).abs() < 0.01, "{p:?}");
    }

    #[test]
    fn a_narrow_bar_names_only_the_current_step() {
        let p = plan(&[80.0; 5], 2, 300.0);
        assert!(!p.all_names);
        assert!(p.rail >= 0.0);
        // The same steps fit with names in a wide bar.
        assert!(plan(&[80.0; 5], 2, 900.0).all_names);
    }

    #[test]
    fn a_single_step_has_no_rail() {
        assert_eq!(plan(&[40.0], 0, 400.0).rail, 0.0);
    }
}
