// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiDownloadRun.vue`: a download run: the bar of the run, then one boxed row per mod. It has no box
//! of its own: it sits in a card. Every row ends in the same three columns, so automated and manual runs line
//! up: a small bar (only while the mod comes in), the state in a fixed width, then the row's buttons. Automated
//! mods go Queued, Downloading, Downloaded by themselves. A manual mod has Open page on its row; once its page is
//! open it shows In your browser until the file is picked up. The folder button picks the file by hand.
//!
//! The events are in [`DownloadRunOutput`]: `open` (with `behind` for a Ctrl, Cmd or middle click, which opens
//! the page in a background tab so the person stays here), `choose` and `get`, each with the id of the mod.

use super::bar::{Bar, Tone as BarTone};
use super::button::{Button, Kind as ButtonKind};
use super::context::{self, Place};
use super::grid::{RowParts, Track};
use super::icon::Icon;
use super::row::Row;
use super::rows::Rows;
use super::state;
use super::status::{Kind as StatusKind, Status};
use super::time_bar::TimeBar;
use super::tokens;
use super::types::{BarSeg, IconName, SegKind};
use eframe::egui;

crate::texts!(TEXTS {
    MODS_OF_THIS_RUN = "Mods of this run";
    DOWNLOADED_OF = "downloaded";
    OF = "of";
    DOWNLOADED = "Downloaded";
    DOWNLOADING = "Downloading";
    IN_YOUR_BROWSER = "In your browser";
    QUEUED = "Queued";
    NOT_DOWNLOADED = "Not downloaded";
    PAUSED = "Paused";
    SKIPPED = "Skipped";
    WRONG_VERSION = "Wrong version";
    MANUAL = "Manual";
    DOWNLOAD = "Download";
    DOWNLOAD_NOW = "Download this mod now";
    OPEN_PAGE = "Open page";
    OPEN_AGAIN = "Open again";
    OPEN_BEHIND = "Ctrl click or middle click opens it behind, so you stay here";
    CHOOSE_FILE = "Choose the file yourself";
});

/// `st`: where one mod of the run stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum St {
    /// Downloaded.
    Done,
    /// Not downloaded.
    Idle,
    /// Downloading.
    Running,
    /// Queued.
    Queued,
    /// Paused.
    Paused,
    /// `now`: to download by hand now.
    Now,
    /// `needs`: needs a download by hand.
    Needs,
    /// Its page is open in the browser.
    Waiting,
    /// The wrong version came.
    Wrong,
    /// Skipped.
    Skipped,
}

/// One mod of a run (`RunItem`).
#[derive(Debug, Clone, PartialEq)]
pub struct RunItem {
    /// What the page maps an event back to.
    pub id: String,
    /// Its name.
    pub name: String,
    /// A quiet word after the name.
    pub meta: String,
    /// Where it stands.
    pub st: St,
    /// The share downloaded, 0 to 1, when it is known.
    pub p: Option<f32>,
    /// Why the row stands as it does, in place of its meta: which version is needed and which came.
    pub why: Option<String>,
    /// Downloaded by Raul (Nexus Premium), not by the person.
    pub auto: bool,
}

impl RunItem {
    /// A mod that stands at `st`, without a share, a reason or automation.
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        meta: impl Into<String>,
        st: St,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            meta: meta.into(),
            st,
            p: None,
            why: None,
            auto: false,
        }
    }

    /// The status of the mod: its kind and its words.
    fn status(&self) -> (StatusKind, String) {
        let share = (100.0 * self.p.unwrap_or(0.0)).round();
        match self.st {
            St::Done => (StatusKind::Ok, DOWNLOADED.to_owned()),
            St::Running => (StatusKind::Dling, format!("{DOWNLOADING} {share:.0} %")),
            St::Waiting => (StatusKind::Dling, IN_YOUR_BROWSER.to_owned()),
            St::Queued => (StatusKind::Wait, QUEUED.to_owned()),
            St::Idle => (StatusKind::Off, NOT_DOWNLOADED.to_owned()),
            St::Paused => (StatusKind::Wait, PAUSED.to_owned()),
            St::Skipped => (StatusKind::Off, SKIPPED.to_owned()),
            St::Wrong => (StatusKind::Warn, WRONG_VERSION.to_owned()),
            St::Now | St::Needs => (StatusKind::Hand, MANUAL.to_owned()),
        }
    }

    /// The quiet word after the name: the reason when there is one, the meta otherwise.
    fn note(&self) -> &str {
        match self.why.as_deref() {
            Some(why) if !why.is_empty() => why,
            _ => &self.meta,
        }
    }
}

/// `fit`: how tall the list may grow before it scrolls: the room its place has.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Fit {
    /// Alone in a Setup card.
    Tall,
    /// Under a folder field in a Setup card.
    Mid,
}

/// The height at which the list starts to scroll (in a dialog or a job card).
pub const LIST_H: f32 = 190.0;
/// The height at which a tall list starts to scroll.
pub const LIST_H_TALL: f32 = 268.0;
/// The height at which a mid list starts to scroll.
pub const LIST_H_MID: f32 = 192.0;
/// The three columns every row of a run ends in: the bar, the state and the buttons.
pub const COLS: [f32; 3] = [56.0, 132.0, 140.0];
/// The width of the actions column: the three columns and the gaps between them.
pub const ACTS_W: f32 = 344.0;

/// What [`DownloadRun::show`] reports.
#[derive(Debug)]
pub struct DownloadRunOutput {
    /// The response of the run's room.
    pub response: egui::Response,
    /// `@open`: Open page was pressed on the mod with this id; `true` asks for a background tab.
    pub open: Option<(String, bool)>,
    /// `@choose`: the folder button was pressed on the mod with this id.
    pub choose: Option<String>,
    /// `@get`: Download was pressed on the automated mod with this id.
    pub get: Option<String>,
}

/// The events of one frame.
#[derive(Debug, Default)]
struct Events {
    open: Option<(String, bool)>,
    choose: Option<String>,
    get: Option<String>,
}

/// A slot of the run.
type Slot<'a> = Box<dyn FnOnce(&mut egui::Ui) + 'a>;

/// A download run (`UiDownloadRun`).
#[must_use]
pub struct DownloadRun<'a> {
    items: &'a [RunItem],
    note: Option<String>,
    plain: bool,
    title: Option<String>,
    sub: Option<String>,
    icon: Option<IconName>,
    fit: Option<Fit>,
    acts: Option<Slot<'a>>,
}

impl<'a> DownloadRun<'a> {
    /// The run of `items`.
    pub fn new(items: &'a [RunItem]) -> Self {
        Self {
            items,
            note: None,
            plain: false,
            title: None,
            sub: None,
            icon: None,
            fit: None,
            acts: None,
        }
    }

    /// `note`: the text under the right end of the bar.
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// `plain`: only the bar, no line of text under it; the caller shows the count elsewhere.
    pub fn plain(mut self, plain: bool) -> Self {
        self.plain = plain;
        self
    }

    /// `title`: a head row over the bar: what this list is, with its buttons (the `acts` slot) on the right.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// `sub`: a muted line under the title.
    #[allow(clippy::should_implement_trait)]
    pub fn sub(mut self, sub: impl Into<String>) -> Self {
        self.sub = Some(sub.into());
        self
    }

    /// `icon`: the icon of the head row (a download arrow).
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// `fit`: how tall the list may grow before it scrolls.
    pub fn fit(mut self, fit: Fit) -> Self {
        self.fit = Some(fit);
        self
    }

    /// The `acts` slot: the buttons of the head row.
    pub fn acts(mut self, slot: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.acts = Some(Box::new(slot));
        self
    }

    /// How many mods are in: downloaded or skipped.
    fn done(&self) -> usize {
        self.items
            .iter()
            .filter(|x| matches!(x.st, St::Done | St::Skipped))
            .count()
    }

    /// The height at which the list starts to scroll.
    fn list_height(&self) -> f32 {
        match self.fit {
            Some(Fit::Tall) => LIST_H_TALL,
            Some(Fit::Mid) => LIST_H_MID,
            None => LIST_H,
        }
    }

    /// The three columns a row ends in: the bar, the state, the buttons.
    fn columns(ui: &mut egui::Ui, item: &RunItem, events: &mut Events) {
        let (cols, _) =
            ui.allocate_exact_size(egui::vec2(ACTS_W, tokens::BTN_HS), egui::Sense::hover());
        let mut left = cols.left();
        let mut cell = |ui: &mut egui::Ui, n: usize, layout: egui::Layout| {
            let room = egui::Rect::from_min_size(
                egui::pos2(left, cols.top()),
                egui::vec2(COLS[n], cols.height()),
            );
            left += COLS[n] + tokens::GAP_M;
            ui.new_child(
                egui::UiBuilder::new()
                    .id_salt(("col", n))
                    .max_rect(room)
                    .layout(layout),
            )
        };
        let start = egui::Layout::left_to_right(egui::Align::Center);
        let mut bar = cell(ui, 0, start);
        match item.st {
            St::Running => {
                Bar::new().p(item.p.unwrap_or(0.0)).show(&mut bar);
            }
            St::Waiting => {
                Bar::new().tone(BarTone::Ind).show(&mut bar);
            }
            _ => {}
        }
        let mut state = cell(ui, 1, start);
        let (kind, label) = item.status();
        let mut status = Status::new().kind(kind).label(label);
        if item.st == St::Wrong
            && let Some(why) = item.why.as_ref()
        {
            status = status.title(why.clone());
        }
        status.show(&mut state);
        let mut buttons = cell(ui, 2, egui::Layout::right_to_left(egui::Align::Center));
        buttons.spacing_mut().item_spacing.x = tokens::GAP_S;
        if item.auto && item.st == St::Idle {
            let get = Button::new()
                .kind(ButtonKind::Sec)
                .sm(true)
                .icon(IconName::Dl)
                .label(DOWNLOAD)
                .title(DOWNLOAD_NOW)
                .show(&mut buttons);
            if get.clicked() {
                events.get = Some(item.id.clone());
            }
        } else if !item.auto && item.st != St::Done {
            // From the right: the folder button stands last.
            let choose = Button::new()
                .kind(ButtonKind::Ghost)
                .sm(true)
                .icon(IconName::Folder)
                .title(CHOOSE_FILE)
                .show(&mut buttons);
            if choose.clicked() {
                events.choose = Some(item.id.clone());
            }
            let open = Button::new()
                .kind(ButtonKind::Sec)
                .sm(true)
                .icon(IconName::Ext)
                .label(if item.st == St::Waiting {
                    OPEN_AGAIN
                } else {
                    OPEN_PAGE
                })
                .title(OPEN_BEHIND)
                .show(&mut buttons);
            let held = buttons.input(|i| i.modifiers.ctrl || i.modifiers.command);
            if open.middle_clicked() {
                events.open = Some((item.id.clone(), true));
            } else if open.clicked() {
                events.open = Some((item.id.clone(), held));
            }
        }
    }

    /// Draws the run without content of its own between the head row and the bar.
    pub fn show(self, ui: &mut egui::Ui) -> DownloadRunOutput {
        self.draw(ui, None)
    }

    /// [`DownloadRun::show`] with the default slot: drawn between the head row and the bar, as in a panel.
    pub fn show_with(
        self,
        ui: &mut egui::Ui,
        slot: impl FnOnce(&mut egui::Ui),
    ) -> DownloadRunOutput {
        self.draw(ui, Some(Box::new(slot)))
    }

    fn draw(mut self, ui: &mut egui::Ui, slot: Option<Slot<'_>>) -> DownloadRunOutput {
        let mut events = Events::default();
        let spacing = ui.ctx().global_style().spacing.item_spacing;
        let done = self.done();
        let count = self.items.len();
        let total = count.max(1) as f32;
        let response = ui
            .scope(|ui| {
                ui.spacing_mut().item_spacing.y = tokens::GAP_M;
                if let Some(title) = self.title.take().filter(|t| !t.is_empty()) {
                    let head = RowParts {
                        lead: Some(Track::Px(24.0)),
                        acts: Some(Track::MaxContent),
                        ..RowParts::default()
                    };
                    let icon = self.icon.unwrap_or(IconName::Dl);
                    let (sub, acts) = (self.sub.take(), self.acts.take());
                    Rows::new().show(ui, |ui| {
                        let mut row = Row::new().parts(head).name(title).lead_slot(move |ui| {
                            Icon::new(icon).size(18.0).show(ui);
                        });
                        if let Some(sub) = sub {
                            row = row.sub(sub);
                        }
                        if let Some(acts) = acts {
                            row = row.acts_slot(acts);
                        }
                        row.show(ui);
                    });
                }
                if let Some(slot) = slot {
                    context::in_place(ui, Place::Panel, |ui| {
                        ui.spacing_mut().item_spacing = spacing;
                        slot(ui);
                    });
                }
                let segs = [BarSeg::new(SegKind::Ok, done as f32)];
                if self.plain {
                    Bar::new().segs(segs).total(total).show(ui);
                } else {
                    let mut bar = TimeBar::new()
                        .segs(segs)
                        .total(total)
                        .left(format!("{done} {OF} {count} {DOWNLOADED_OF}"))
                        .centre(format!("{:.0} %", (100.0 * done as f32 / total).round()));
                    if let Some(note) = self.note.take() {
                        bar = bar.right(note);
                    }
                    bar.show(ui);
                }

                // The row that downloads now sits in the middle of the list whenever another one starts.
                let running = self.items.iter().position(|x| x.st == St::Running);
                let key = ui.scope_id().with("running");
                let follow = state::get::<Option<usize>>(ui.ctx(), key) != Some(running);
                state::set(ui.ctx(), key, running);
                let builder = egui::UiBuilder::new()
                    .accessibility_role(egui::Role::Group)
                    .accessibility_label(MODS_OF_THIS_RUN);
                ui.scope_builder(builder, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt(ui.next_auto_id())
                        .max_height(self.list_height())
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            context::in_place(ui, Place::Run, |ui| {
                                Rows::new().show(ui, |ui| {
                                    for (i, item) in self.items.iter().enumerate() {
                                        let events = &mut events;
                                        let row = Row::new()
                                            .parts(RowParts {
                                                acts: Some(Track::Px(ACTS_W)),
                                                ..RowParts::default()
                                            })
                                            .name(item.name.as_str())
                                            .note(item.note())
                                            .acts_slot(move |ui| {
                                                ui.spacing_mut().item_spacing = spacing;
                                                Self::columns(ui, item, events);
                                            })
                                            .show(ui);
                                        if follow && running == Some(i) {
                                            ui.scroll_to_rect(
                                                row.response.rect,
                                                Some(egui::Align::Center),
                                            );
                                        }
                                    }
                                });
                            });
                        });
                });
            })
            .response;
        DownloadRunOutput {
            response,
            open: events.open,
            choose: events.choose,
            get: events.get,
        }
    }
}

crate::texts!(DEMO {
    DEMO_TITLE = "Automated downloads";
    DEMO_SUB = "From Nexus Mods, with your Premium account";
    DEMO_NOTE = "2 MB a second";
    DEMO_FLORA = "Wasteland Flora Overhaul";
    DEMO_LIGHTS = "Interior Lighting Overhaul";
    DEMO_WEAPONS = "Weapon Mods Expanded";
    DEMO_SIGNS = "Frontier Signs";
    DEMO_ROADS = "Roads of the Mojave";
    DEMO_ROCKS = "Copper Rocks";
    DEMO_BIRDS = "Desert Birds";
    DEMO_SIZE = "120 MB";
    DEMO_WHY = "Version 2.1 is needed, 2.0 came";
    DEMO_START = "Start";
    DEMO_PICKED = "The last press";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let mod_at = |id: &str, name: &str, st: St| RunItem::new(id, name, DEMO_SIZE, st);
    let automated = [
        mod_at("flora", DEMO_FLORA, St::Done),
        RunItem {
            p: Some(0.42),
            auto: true,
            ..mod_at("lights", DEMO_LIGHTS, St::Running)
        },
        RunItem {
            auto: true,
            ..mod_at("weapons", DEMO_WEAPONS, St::Queued)
        },
        RunItem {
            auto: true,
            ..mod_at("signs", DEMO_SIGNS, St::Idle)
        },
        RunItem {
            auto: true,
            ..mod_at("roads", DEMO_ROADS, St::Paused)
        },
    ];
    let manual = [
        mod_at("rocks", DEMO_ROCKS, St::Needs),
        mod_at("birds", DEMO_BIRDS, St::Waiting),
        RunItem {
            why: Some(DEMO_WHY.to_owned()),
            ..mod_at("flora", DEMO_FLORA, St::Wrong)
        },
        mod_at("signs", DEMO_SIGNS, St::Skipped),
    ];
    let key = ui.scope_id().with("download-run-demo");
    state::with(ui, key, String::new, |ui, said| {
        let first = ui
            .push_id("automated", |ui| {
                DownloadRun::new(&automated)
                    .title(DEMO_TITLE)
                    .sub(DEMO_SUB)
                    .note(DEMO_NOTE)
                    .acts(|ui| {
                        Button::new()
                            .label(DEMO_START)
                            .kind(ButtonKind::Primary)
                            .sm(true)
                            .show(ui);
                    })
                    .show_with(ui, |ui| {
                        ui.label(format!("{DEMO_PICKED}: {said}"));
                    })
            })
            .inner;
        ui.add_space(tokens::GAP_L);
        let second = ui
            .push_id("manual", |ui| {
                DownloadRun::new(&manual).plain(true).fit(Fit::Mid).show(ui)
            })
            .inner;
        for out in [first, second] {
            if let Some(id) = out.get.or(out.choose).or(out.open.map(|(id, _)| id)) {
                *said = id;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn item(id: &str, st: St) -> RunItem {
        RunItem::new(id, format!("Mod {id}"), "120 MB", st)
    }

    #[test]
    fn every_state_has_its_status_and_the_reason_stands_in_for_the_meta() {
        let all = [
            (St::Done, StatusKind::Ok, "Downloaded"),
            (St::Running, StatusKind::Dling, "Downloading 42 %"),
            (St::Waiting, StatusKind::Dling, "In your browser"),
            (St::Queued, StatusKind::Wait, "Queued"),
            (St::Idle, StatusKind::Off, "Not downloaded"),
            (St::Paused, StatusKind::Wait, "Paused"),
            (St::Skipped, StatusKind::Off, "Skipped"),
            (St::Wrong, StatusKind::Warn, "Wrong version"),
            (St::Now, StatusKind::Hand, "Manual"),
            (St::Needs, StatusKind::Hand, "Manual"),
        ];
        for (st, kind, label) in all {
            let x = RunItem {
                p: Some(0.42),
                ..item("a", st)
            };
            assert_eq!(x.status(), (kind, label.to_owned()), "{st:?}");
        }
        assert_eq!(item("a", St::Running).status().1, "Downloading 0 %");
        let mut x = item("a", St::Wrong);
        assert_eq!(x.note(), "120 MB");
        x.why = Some(String::new());
        assert_eq!(x.note(), "120 MB");
        x.why = Some("2.1 is needed".to_owned());
        assert_eq!(x.note(), "2.1 is needed");
    }

    #[test]
    fn the_run_counts_what_is_in_and_the_fit_sets_the_height_of_the_list() {
        let items = [
            item("a", St::Done),
            item("b", St::Skipped),
            item("c", St::Queued),
        ];
        let run = DownloadRun::new(&items);
        assert_eq!(run.done(), 2);
        assert_eq!(run.list_height(), LIST_H);
        assert_eq!(
            DownloadRun::new(&items).fit(Fit::Tall).list_height(),
            LIST_H_TALL
        );
        assert_eq!(
            DownloadRun::new(&items).fit(Fit::Mid).list_height(),
            LIST_H_MID
        );
        testing::assert_close(COLS.iter().sum::<f32>() + 2.0 * tokens::GAP_M, ACTS_W);
    }

    #[test]
    fn the_bar_says_how_many_are_in_and_the_rows_end_in_the_same_columns() {
        let items = [
            RunItem {
                p: Some(0.5),
                auto: true,
                ..item("a", St::Running)
            },
            item("b", St::Done),
            item("c", St::Needs),
            item("d", St::Skipped),
        ];
        let mut h = testing::harness(|ui| {
            let out = DownloadRun::new(&items).note("2 MB a second").show(ui);
            assert!(out.open.is_none() && out.choose.is_none() && out.get.is_none());
        });
        h.run_steps(3);
        assert!(h.query_by_label("2 of 4 downloaded").is_some());
        assert!(h.query_by_label("50 %").is_some());
        assert!(h.query_by_label("2 MB a second").is_some());
        assert!(
            h.query_by_role_and_label(egui::Role::Group, "Mods of this run")
                .is_some()
        );
        assert!(h.query_by_label("Mod a \u{b7} 120 MB").is_some());
        let running = h.get_by_label("Downloading 50 %").rect();
        let done = h.get_by_label("Downloaded").rect();
        let manual = h.get_by_label("Manual").rect();
        testing::assert_close(running.left(), done.left());
        testing::assert_close(done.left(), manual.left());
        let bars: Vec<_> = h
            .query_all_by_role(egui::Role::ProgressIndicator)
            .map(|n| (n.rect(), n.accesskit_node().numeric_value()))
            .collect();
        assert_eq!(
            bars.len(),
            2,
            "the bar of the run and the bar of the running mod"
        );
        assert_eq!(bars[0].1, Some(2.0));
        assert_eq!(bars[1].1, Some(50.0));
        testing::assert_close(bars[1].0.width(), COLS[0]);
        testing::assert_close(running.left() - bars[1].0.right(), tokens::GAP_M);
        // No buttons on an automated mod that runs, nor on one that is in; a skipped one keeps them.
        assert_eq!(
            h.query_all_by_role_and_label(egui::Role::Button, "Open page")
                .count(),
            2
        );
    }

    #[test]
    fn the_buttons_of_a_row_report_the_mod_and_a_ctrl_or_middle_click_opens_behind() {
        let items = [
            item("hand", St::Needs),
            RunItem {
                auto: true,
                ..item("auto", St::Idle)
            },
        ];
        let mut h = testing::harness_state(Vec::<String>::new(), |ui, seen| {
            let out = DownloadRun::new(&items).plain(true).show(ui);
            if let Some((id, behind)) = out.open {
                seen.push(format!("open {id} {behind}"));
            }
            seen.extend(out.choose.map(|id| format!("choose {id}")));
            seen.extend(out.get.map(|id| format!("get {id}")));
        });
        h.run_steps(3);
        assert!(
            h.query_by_label("0 of 2 downloaded").is_none(),
            "plain: only the bar"
        );
        h.get_by_role_and_label(egui::Role::Button, "Open page")
            .click();
        h.run_steps(2);
        h.get_by_role_and_label(egui::Role::Button, "Open page")
            .click_modifiers(egui::Modifiers::CTRL);
        h.run_steps(2);
        h.get_by_role_and_label(egui::Role::Button, "Open page")
            .click_button(egui::PointerButton::Middle);
        h.run_steps(2);
        h.get_by_role_and_label(egui::Role::Button, "Choose the file yourself")
            .click();
        h.run_steps(2);
        h.get_by_role_and_label(egui::Role::Button, "Download")
            .click();
        h.run_steps(2);
        assert_eq!(
            *h.state(),
            [
                "open hand false",
                "open hand true",
                "open hand true",
                "choose hand",
                "get auto"
            ]
        );
    }

    #[test]
    fn the_head_row_names_the_run_and_the_slot_sits_in_a_panel() {
        let items = [
            item("a", St::Waiting),
            RunItem {
                why: Some("2.1 is needed".to_owned()),
                ..item("b", St::Wrong)
            },
        ];
        let mut h = testing::harness_state(0_u32, |ui, presses| {
            DownloadRun::new(&items)
                .title("Automated downloads")
                .sub("From Nexus Mods")
                .icon(IconName::Box)
                .fit(Fit::Tall)
                .acts(|ui| {
                    if Button::new().label("Start").sm(true).show(ui).clicked() {
                        *presses += 1;
                    }
                })
                .show_with(ui, |ui| {
                    assert_eq!(context::place(ui), Some(Place::Panel));
                    ui.label("Between");
                });
        });
        h.run_steps(3);
        let title = h.get_by_label("Automated downloads").rect();
        let between = h.get_by_label("Between").rect();
        let bar = h
            .query_all_by_role(egui::Role::ProgressIndicator)
            .next()
            .expect("the bar of the run")
            .rect();
        assert!(title.bottom() < between.top() && between.bottom() < bar.top());
        assert!(h.query_by_label("From Nexus Mods").is_some());
        assert!(h.query_by_label("Mod b \u{b7} 2.1 is needed").is_some());
        assert!(h.query_by_label("In your browser").is_some());
        assert!(
            h.query_by_role_and_label(egui::Role::Button, "Open again")
                .is_some()
        );
        h.get_by_role_and_label(egui::Role::Button, "Start").click();
        h.run_steps(2);
        assert_eq!(*h.state(), 1);
    }

    #[test]
    fn the_demo_draws() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
    }
}
