// SPDX-License-Identifier: GPL-3.0-only
//! Draws the Game settings page from its [`Snapshot`] with the `ui` components (`GamePage.vue`, `GameRow.vue`) and
//! answers with [`Act`]s. It holds no state: a component that edits a value in place gets a copy of it, and what the
//! copy became is reported as an act.

use super::view::{
    Act, BarView, Body, Choice, Control, IniView, Item, MatchView, ProblemView, RowView,
    SectionView, SettingsView, Snapshot,
};
use super::{
    ADVANCED, ADVANCED_SHOW, CAP_FIELD, CAP_RANGE, CAP_UNIT, DISCARD, HAND_BACK, HAND_SWITCH,
    HELP_MATCH, INI_NONE, INI_OPEN, INI_SEARCH, LABEL_MATCH, MATCH_DPI_LABEL, MATCH_DPI_UNIT,
    MATCH_GAME_LABEL, MATCH_RESULT, MATCH_SENS_LABEL, MATCH_SENS_UNIT, MATCH_USE, NARROW_BAR,
    NO_INSTANCE, READ_AGAIN, READING, SAVE,
};
use crate::pages::parts::{confirm, page_acts};
use crate::ui::button::{Button, Kind as ButtonKind};
use crate::ui::field::{Field, Type};
use crate::ui::ini::Ini;
use crate::ui::notice::{Kind as NoticeKind, Notice};
use crate::ui::page_bar::PageBar;
use crate::ui::select::Select;
use crate::ui::set_gap::SetGap;
use crate::ui::set_row::SetRow;
use crate::ui::set_section::SetSection;
use crate::ui::settings::Settings;
use crate::ui::slider::Slider;
use crate::ui::switch::Switch;
use crate::ui::tag::Tag;
use crate::ui::text::{Spacing, Text};
use crate::ui::types::IconName;
use eframe::egui;

/// What the person did in the page this frame: the slots of a component all push here, so it is shared, not borrowed.
#[derive(Debug, Default)]
pub struct Acts(std::cell::RefCell<Vec<Act>>);

impl Acts {
    /// Records one act.
    pub fn push(&self, act: Act) {
        self.0.borrow_mut().push(act);
    }

    /// Every act recorded, in order.
    pub fn take(&self) -> Vec<Act> {
        std::mem::take(&mut self.0.borrow_mut())
    }
}

/// The room the page keeps under its last row while the unsaved bar floats over it.
pub const BAR_ROOM: f32 = crate::ui::tokens::BTN_H * 2.0 + crate::ui::tokens::GAP_L;

// ---------------------------------------------------------------------------------------------------------------
// The bar

/// The page bar: title, the state line, the advanced toggle, and Save changes with Discard in the ⋮ menu.
pub fn bar(ui: &mut egui::Ui, bar: &BarView, acts: &Acts) {
    let narrow = ui.available_width() < NARROW_BAR;
    let save = page_acts::Act::new(SAVE)
        .icon(IconName::Check)
        .dis(!bar.can_save);
    let discard = [page_acts::Act::new(DISCARD).dis(!bar.can_discard)];
    let mut out = PageBar::new(crate::catalogue::PAGE_GAME_SETTINGS).icon(IconName::Sliders);
    if !narrow {
        out = out.status(bar.state.clone());
    }
    if let Some(words) = bar.unsaved {
        out = out.note(words);
    }
    let mut pressed = page_acts::Pressed::default();
    let mut advanced = false;
    out = out.actions(|ui| {
        let mut toggle = Button::new()
            .kind(ButtonKind::Ghost)
            .sm(true)
            .icon(if bar.advanced {
                IconName::Check
            } else {
                IconName::Sliders
            })
            .pressed(bar.advanced);
        toggle = if narrow {
            toggle.title(ADVANCED_SHOW)
        } else {
            toggle.label(ADVANCED_SHOW)
        };
        advanced = toggle.show(ui).clicked();
        if bar.unsaved.is_some() {
            pressed = page_acts::show(ui, Some(&save), &discard, false);
        }
    });
    out.show(ui);
    if advanced {
        acts.push(Act::Advanced);
    }
    if pressed.main {
        acts.push(Act::Save);
    }
    if pressed.pick == Some(0) {
        acts.push(Act::Discard);
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The body

/// The body of the page.
pub fn body(ui: &mut egui::Ui, snap: &Snapshot, acts: &Acts) {
    match &snap.body {
        Body::NoInstance => {
            Text::new()
                .text(NO_INSTANCE)
                .spacing(Spacing::Note)
                .show(ui);
        }
        Body::Reading => {
            Notice::new(NoticeKind::Acc, READING).spin(true).show(ui);
        }
        Body::Settings(settings) => settings_body(ui, settings, acts),
    }
}

fn problem(ui: &mut egui::Ui, problem: &ProblemView, acts: &Acts) {
    let mut notice =
        Notice::new(NoticeKind::Err, problem.what.clone()).details(problem.detail.clone());
    if problem.retry {
        notice = notice.action(|ui| {
            if Button::new()
                .kind(ButtonKind::Ghost)
                .sm(true)
                .label(READ_AGAIN)
                .show(ui)
                .clicked()
            {
                acts.push(Act::TryAgain);
            }
        });
    }
    notice.show(ui);
}

fn settings_body(ui: &mut egui::Ui, settings: &SettingsView, acts: &Acts) {
    for (n, one) in settings.problems.iter().enumerate() {
        ui.push_id(("game-problem", n), |ui| problem(ui, one, acts));
    }
    Settings::new().show(ui, |ui| {
        sections(ui, &settings.sections, settings.scroll.as_deref(), acts);
        if let Some(files) = &settings.ini {
            let heading = SetSection::new(ADVANCED)
                .id(egui::Id::unique(("game-section", ADVANCED)))
                .show(ui, |ui| ini(ui, files, acts));
            if settings.scroll.as_deref() == Some(ADVANCED) {
                heading.scroll_to_me(Some(egui::Align::Min));
            }
        }
    });
}

/// The sections of the options, which the page and the benchmark editor both draw.
pub fn sections(ui: &mut egui::Ui, all: &[SectionView], scroll: Option<&str>, acts: &Acts) {
    for section in all {
        let heading = SetSection::new(section.title)
            .id(egui::Id::unique(("game-section", section.id)))
            .show(ui, |ui| {
                let end = section.items.len().saturating_sub(1);
                for (n, item) in section.items.iter().enumerate() {
                    match item {
                        Item::Row(one) => row(ui, one, n == end, acts),
                        Item::Gap => {
                            SetGap::new().show(ui);
                        }
                        Item::Match(m) => matching(ui, m, n == end, acts),
                    }
                }
            });
        if scroll == Some(section.id) {
            heading.scroll_to_me(Some(egui::Align::Min));
        }
    }
}

/// One option as a settings row (`GameRow.vue`).
fn row(ui: &mut egui::Ui, row: &RowView, last: bool, acts: &Acts) {
    let setting = row.setting;
    ui.push_id(("game-row", setting.id()), |ui| {
        let mut one = SetRow::new(setting.label()).last(last);
        if let Some(help) = row.help {
            one = one.help(help);
        }
        if let Some(need) = row.need {
            one = one.need(need);
        }
        if let Some(state) = row.state {
            one = one.state(state);
        }
        if row.hand && !row.dis {
            one = one.before(|ui| {
                if Button::new()
                    .kind(ButtonKind::Ghost)
                    .sm(true)
                    .icon(IconName::Edit)
                    .title(HAND_SWITCH)
                    .show(ui)
                    .clicked()
                {
                    acts.push(Act::Hand(setting));
                }
            });
        }
        one.show_with(ui, |ui| control(ui, row, acts));
    });
}

/// The control of a row: what its type asks for, a switch, a slider, a choice, or the hand edit's text.
fn control(ui: &mut egui::Ui, row: &RowView, acts: &Acts) {
    let setting = row.setting;
    let label = setting.label();
    match &row.control {
        Control::Switch(on) => {
            let mut now = *on;
            if Switch::new(&mut now, label).dis(row.dis).show(ui).changed() {
                acts.push(Act::Set(setting, Choice::On(now)));
            }
        }
        Control::Slider {
            value,
            min,
            max,
            step,
            unit,
            names,
        } => {
            let mut now = *value;
            if Slider::new(&mut now, *min, *max, label)
                .step(*step)
                .unit(*unit)
                .names(names.clone())
                .dis(row.dis)
                .show(ui)
                .changed()
            {
                acts.push(Act::Set(setting, Choice::Number(now)));
            }
        }
        Control::Choice { value, opts, dis } => {
            let mut now = value.clone();
            if Select::new(&mut now, opts.clone(), label)
                .dis(*dis || row.dis)
                .show(ui)
                .changed()
            {
                acts.push(Act::Set(setting, Choice::Pick(now)));
            }
        }
        Control::Cap { value, opts, field } => {
            let mut now = value.clone();
            if Select::new(&mut now, opts.clone(), label)
                .dis(row.dis)
                .show(ui)
                .changed()
            {
                acts.push(Act::CapPick(now));
            }
            if let Some(field) = field {
                let mut text = field.text.clone();
                let mut one = Field::new(egui::Id::unique("game-cap-field"), &mut text, CAP_FIELD)
                    .kind(Type::Number)
                    .narrow(true)
                    .unit(CAP_UNIT)
                    .min(20.0)
                    .step(1.0)
                    .dis(row.dis);
                if field.error {
                    one = one.error(CAP_RANGE);
                }
                let out = one.show(ui);
                // Enter commits the cap only while the field itself is focused: Enter elsewhere must not raise
                // "Use 20 to 500" for a cap the person never left half-typed (B41).
                let commit = out.enter || out.blur;
                if out.response.changed() {
                    acts.push(Act::CapText(text.clone()));
                }
                if commit {
                    acts.push(Act::CapCommit(text));
                }
            }
        }
        Control::Hand { text } => {
            Tag::new(text.clone()).show(ui);
            if row.open_ini
                && Button::new()
                    .kind(ButtonKind::Ghost)
                    .sm(true)
                    .label(INI_OPEN)
                    .show(ui)
                    .clicked()
            {
                acts.push(Act::OpenIni(setting));
            }
            if Button::new()
                .kind(ButtonKind::Ghost)
                .sm(true)
                .label(HAND_BACK.replace("{kind}", setting.kind_word()))
                .dis(row.dis)
                .show(ui)
                .clicked()
            {
                acts.push(Act::Back(setting));
            }
        }
    }
}

/// The match rows: the game, its two numbers (read only until ADR 0030's constant is measured) and the result.
fn matching(ui: &mut egui::Ui, m: &MatchView, last: bool, acts: &Acts) {
    ui.push_id("game-match", |ui| {
        SetRow::new(LABEL_MATCH)
            .title(HELP_MATCH)
            .show_with(ui, |ui| {
                let mut game = m.game.clone();
                if Select::new(&mut game, m.games.clone(), MATCH_GAME_LABEL)
                    .show(ui)
                    .changed()
                {
                    acts.push(Act::MatchGame(game));
                }
                for (id, value, label, unit) in [
                    (
                        "game-match-sens",
                        &m.sens,
                        MATCH_SENS_LABEL,
                        MATCH_SENS_UNIT,
                    ),
                    ("game-match-dpi", &m.dpi, MATCH_DPI_LABEL, MATCH_DPI_UNIT),
                ] {
                    let mut text = value.clone();
                    Field::new(egui::Id::unique(id), &mut text, label)
                        .kind(Type::Number)
                        .narrow(true)
                        .unit(unit)
                        .ro(true)
                        .show(ui);
                }
            });
        SetRow::new(MATCH_RESULT)
            .state(m.result)
            .last(last)
            .show_with(ui, |ui| {
                Button::new()
                    .kind(ButtonKind::Ghost)
                    .sm(true)
                    .label(MATCH_USE)
                    .dis(true)
                    .show(ui);
            });
    });
}

/// The INI files of the Advanced section.
fn ini(ui: &mut egui::Ui, view: &IniView, acts: &Acts) {
    let mut file = view.file.clone();
    let mut q = view.q.clone();
    let out = Ini::new(
        &mut file,
        &mut q,
        &view.files,
        &[],
        INI_NONE,
        INI_SEARCH.replace("{file}", &view.file),
        &view.sections,
        view.empty.clone(),
    )
    .show(ui);
    if file != view.file {
        acts.push(Act::IniFile(file));
    }
    if q != view.q {
        acts.push(Act::IniQuery(q));
    }
    if let Some((id, text)) = out.edit {
        acts.push(Act::IniEdit(id, text));
    }
    if let Some(id) = out.go {
        acts.push(Act::Go(id));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// What floats

/// The question, over the page.
pub fn over(ui: &mut egui::Ui, snap: &Snapshot, acts: &Acts) {
    if let Some(ask) = &snap.ask
        && let Some(answer) = confirm::show(ui, ask)
    {
        acts.push(Act::Answer(answer));
    }
}
