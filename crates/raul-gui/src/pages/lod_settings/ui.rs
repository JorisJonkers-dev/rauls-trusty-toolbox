// SPDX-License-Identifier: GPL-3.0-only
//! Draws the LOD settings of the Settings tab of the LOD page (`FarPage.vue` and `LodAdvanced.vue`) from [`TuneView`]
//! with the `ui` components, and answers with [`Act`]s. The drafts of the text fields are the one thing a component
//! edits in place: they are the controller's own, passed next to the view.

use super::view::{AdvRow, AdvView, FineView, Mark, ProblemView, ReadyView, TuneBody, TuneView};
use super::{
    Act, BANNER, LOCKED, MARK_NOT_SAVED, MARK_SAVING, MARK_SET, PREFS_NOT_SAVED, RESTORE, RUN_NOTE,
    SECTION_ADVANCED, SECTION_FINE_TUNE, STATE_READING, TEXTURE_SUB, TEXTURE_TITLE, TREES_SUB,
    TREES_TITLE, UNDERSTAND, UNDO, WARNING_WORD,
};
use crate::pages::lod::RETRY;
use crate::ui::button::{Button, Kind as ButtonKind};
use crate::ui::checkbox::Checkbox;
use crate::ui::empty::Empty;
use crate::ui::field::Field as TextField;
use crate::ui::notice::{Kind as NoticeKind, Notice};
use crate::ui::select::Select;
use crate::ui::set_gap::SetGap;
use crate::ui::set_row::SetRow;
use crate::ui::set_section::SetSection;
use crate::ui::status::{Kind as StatusKind, Status};
use crate::ui::switch::Switch;
use crate::ui::tag::Tag;
use crate::ui::types::{IconName, Tone};
use eframe::egui;
use raul_ui_model::pages::lod_settings::Field;

/// What the person did in the settings this frame: the slots of a component all push here.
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

/// A problem as an inline notice with its Details.
fn problem(ui: &mut egui::Ui, p: &ProblemView) {
    Notice::new(NoticeKind::Err, p.what.clone())
        .inline(true)
        .details(p.details.clone())
        .show(ui);
}

/// The settings below the Quality section: a run's note, then the options by the state of their read.
pub fn show(ui: &mut egui::Ui, view: &TuneView, drafts: &mut [Field], acts: &Acts) {
    ui.push_id("tune-run", |ui| {
        if view.run_note {
            Notice::new(NoticeKind::Acc, RUN_NOTE)
                .inline(true)
                .spin(true)
                .show(ui);
        }
    });
    match &view.body {
        TuneBody::Reading => {
            Empty::new(STATE_READING).loading(true).show(ui);
        }
        TuneBody::Failed(why) => {
            problem(ui, why);
            if Button::new().label(RETRY).show(ui).clicked() {
                acts.push(Act::Retry);
            }
        }
        TuneBody::Ready(ready) => ready_body(ui, ready, drafts, acts),
    }
}

fn ready_body(ui: &mut egui::Ui, ready: &ReadyView, drafts: &mut [Field], acts: &Acts) {
    ui.push_id("tune-restore-problem", |ui| {
        if let Some(why) = &ready.restore_problem {
            problem(ui, why);
        }
    });
    ui.push_id("tune-fine", |ui| fine(ui, &ready.fine, acts));
    ui.push_id("tune-advanced", |ui| {
        if let Some(adv) = &ready.advanced {
            advanced(ui, adv, drafts, acts);
        }
    });
}

fn fine(ui: &mut egui::Ui, view: &FineView, acts: &Acts) {
    ui.push_id("tune-texture-problem", |ui| {
        if let Some(why) = &view.problem {
            problem(ui, why);
        }
    });
    SetSection::new(SECTION_FINE_TUNE).show(ui, |ui| {
        let mut texture = view.texture.clone();
        SetRow::new(TEXTURE_TITLE)
            .help(TEXTURE_SUB)
            .show_with(ui, |ui| {
                Select::new(&mut texture, view.textures.clone(), TEXTURE_TITLE)
                    .dis(view.busy)
                    .show(ui);
            });
        if let Ok(size) = texture.parse::<u32>()
            && texture != view.texture
        {
            acts.push(Act::Texture(size));
        }
        if let Some((now, names)) = &view.trees {
            let mut value = now.clone();
            SetRow::new(TREES_TITLE)
                .help(TREES_SUB)
                .show_with(ui, |ui| {
                    Select::new(&mut value, names.clone(), TREES_TITLE)
                        .dis(view.busy)
                        .show(ui);
                });
            if value != *now
                && let Some(at) = names.iter().position(|n| *n == value)
            {
                acts.push(Act::Trees(at));
            }
        }
        SetGap::new().show(ui);
        SetRow::new("").show_with(ui, |ui| {
            if Button::new()
                .kind(ButtonKind::Ghost)
                .sm(true)
                .icon(IconName::Undo)
                .label(RESTORE)
                .dis(!view.restorable || view.busy)
                .show(ui)
                .clicked()
            {
                acts.push(Act::Restore);
            }
            if view.can_undo
                && Button::new()
                    .kind(ButtonKind::Ghost)
                    .sm(true)
                    .icon(IconName::Undo)
                    .label(UNDO)
                    .dis(view.busy)
                    .show(ui)
                    .clicked()
            {
                acts.push(Act::Undo);
            }
        });
    });
}

fn advanced(ui: &mut egui::Ui, view: &AdvView, drafts: &mut [Field], acts: &Acts) {
    SetSection::new(SECTION_ADVANCED).show(ui, |ui| {
        Notice::new(NoticeKind::Warn, WARNING_WORD)
            .inline(true)
            .details(BANNER)
            .show(ui);
        let mut understood = view.understood;
        let lock = (!view.understood).then_some(LOCKED);
        let mut row = SetRow::new(UNDERSTAND);
        if let Some(lock) = lock {
            row = row.help(lock);
        }
        row.show_with(ui, |ui| {
            if Checkbox::new(&mut understood, UNDERSTAND)
                .dis(view.understood)
                .show(ui)
                .changed()
                && understood
            {
                acts.push(Act::Understand);
            }
        });
        if view.prefs_note {
            Notice::new(NoticeKind::Info, PREFS_NOT_SAVED)
                .inline(true)
                .show(ui);
        }
        for row in &view.rows {
            if let Some(field) = drafts.get_mut(row.at) {
                ui.push_id(("tune-row", row.at), |ui| adv_row(ui, row, field, acts));
            }
        }
    });
}

fn adv_row(ui: &mut egui::Ui, row: &AdvRow, field: &mut Field, acts: &Acts) {
    let mark = row.mark;
    let mut set = SetRow::new(row.label.clone()).help(row.help.clone());
    if let Some(err) = &row.err {
        set = set.err(err.clone());
    }
    if mark != Mark::None {
        set = set.before(move |ui| match mark {
            Mark::Changed => {
                Tag::new(MARK_SET).tone(Tone::Info).show(ui);
            }
            Mark::Saving => {
                Status::new()
                    .kind(StatusKind::Run)
                    .label(MARK_SAVING)
                    .show(ui);
            }
            Mark::NotSaved => {
                Status::new()
                    .kind(StatusKind::Err)
                    .label(MARK_NOT_SAVED)
                    .show(ui);
            }
            Mark::None => {}
        });
    }
    set.show_with(ui, |ui| {
        if let Some(on) = row.switch {
            let mut value = on;
            if Switch::new(&mut value, row.control.clone())
                .dis(row.locked)
                .show(ui)
                .changed()
            {
                acts.push(Act::Switch(row.at, value));
            }
        } else {
            let out = TextField::new(
                egui::Id::unique(("lod-adv", row.at)),
                &mut field.draft,
                row.control.clone(),
            )
            .compact(true)
            .mono(true)
            .dis(row.locked || mark == Mark::Saving)
            .show(ui);
            if out.blur || out.enter {
                acts.push(Act::Leave(row.at));
            }
        }
    });
}
