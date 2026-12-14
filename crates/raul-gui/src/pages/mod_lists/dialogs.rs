// SPDX-License-Identifier: GPL-3.0-only
//! The two dialogs the Collections page owns, built from `crate::ui` (the demo's `NexusLinkDialog.vue` and
//! `ExportDialog.vue`): Install from Nexus…, with its link, its check and what it adds, and Export profile….

use super::slots::Slots;
use super::view::{Act, Snapshot};
use super::{
    ExportAct, ML_ADD_AS, ML_ADD_COLLECTION, ML_ADD_NEEDS_TTW, ML_ADD_NOTE, ML_ADD_TO, ML_ADDING,
    ML_ASKING_NEXUS, ML_BACK_BUTTON, ML_CANCEL, ML_CHECK, ML_CHECKING, ML_CHECKING_SUB, ML_CHOOSE,
    ML_ENABLED_STATE, ML_EXPORT_FOR, ML_EXPORT_NAME, ML_EXPORT_SAVE, ML_EXPORTING, ML_GAME_FILES,
    ML_GOES_IN, ML_LINK, ML_LINK_HINT, ML_MADE_FOR, ML_MOD_FILES, ML_MODS_LABEL, ML_MODS_ORDER,
    ML_MODS_SIZE, ML_NAME_EMPTY, ML_NAME_TAKEN, ML_NEW_PROFILE, ML_NEW_VEGAS, ML_NEXUS_ADD,
    ML_NEXUS_ASK, ML_NEXUS_CHECK_FAILED, ML_NEXUS_IDS, ML_PLUGIN_NAMES, ML_PROFILE_NAME,
    ML_REVISION_LABEL, ML_SAVE_TO, ML_STAYS_OUT, ML_WITH_TTW, NameError, NexusAct, egui, model,
    validate_name,
};
use crate::ui::bar::{Bar, Tone as BarTone};
use crate::ui::button::{Button, Kind as ButtonKind};
use crate::ui::dialog::{Dialog, Size};
use crate::ui::field::Field;
use crate::ui::grid::{RowParts, Track};
use crate::ui::kv::{Kv, KvItem};
use crate::ui::notice::{Kind as NoticeKind, Notice};
use crate::ui::path::Path;
use crate::ui::row::Row as UiRow;
use crate::ui::rows::Rows;
use crate::ui::seg::{Opt, Seg};
use crate::ui::status::{Kind as StatusKind, Status};
use crate::ui::tag::Tag;
use crate::ui::text::{Spacing, Text};
use crate::ui::types::IconName;

/// The ids of the choices of where a collection goes.
const NEW: &str = "new";
const HERE: &str = "here";
/// The ids of the choices of what a collection is made for.
const VANILLA: &str = "vanilla";
const WITH_TTW: &str = "ttw";

impl Slots<'_> {
    /// The Install from Nexus… dialog: the link, what the check says, and where the collection goes.
    #[allow(clippy::too_many_lines)] // one dialog in three steps: the link, the check and what it adds
    pub(super) fn nexus_dialog(&mut self, ui: &mut egui::Ui, snap: &Snapshot) {
        let Some(add) = self.nexus.as_mut() else {
            return;
        };
        let acts = &self.acts;
        let d = &snap.dialogs;
        if let Some(c) = add.check.clone() {
            let names: Vec<&str> = d.names.iter().map(String::as_str).collect();
            let problem = if add.new_profile {
                validate_name(&add.profile_name, &names, None).err()
            } else {
                None
            };
            let ready = problem.is_none()
                && !add.saving
                && !d.still_saving
                && (!c.needs_ttw || d.ttw_ready);
            let label = if add.saving {
                ML_ADDING
            } else {
                ML_ADD_COLLECTION
            };
            let mut here = if add.new_profile { NEW } else { HERE }.to_owned();
            let name_error = problem.map(|why| match why {
                NameError::Empty => ML_NAME_EMPTY,
                _ => ML_NAME_TAKEN,
            });
            let failure = add.failure.clone();
            let size = model::size_words(c.bytes);
            let items = vec![
                KvItem::new(ML_REVISION_LABEL, c.revision.to_string()),
                KvItem::new(
                    ML_MODS_LABEL,
                    ML_MODS_SIZE
                        .replace("{n}", &c.mods.to_string())
                        .replace("{size}", &size),
                ),
            ];
            let (saving, new_profile) = (add.saving, add.new_profile);
            let profile = d.profile.clone();
            let ttw_missing = c.needs_ttw && !d.ttw_ready;
            let out = Dialog::new(c.name.clone())
                .size(Size::Wide)
                .closable(true)
                .actions(|ui| {
                    let (back, act) = if saving {
                        (ML_CANCEL, NexusAct::Cancel)
                    } else {
                        (ML_BACK_BUTTON, NexusAct::Back)
                    };
                    if Button::new()
                        .kind(ButtonKind::Ghost)
                        .label(back)
                        .show(ui)
                        .clicked()
                    {
                        acts.borrow_mut().push(Act::Nexus(act));
                    }
                    if Button::new()
                        .kind(ButtonKind::Primary)
                        .icon(IconName::Plus)
                        .label(label)
                        .dis(!ready)
                        .show(ui)
                        .clicked()
                    {
                        acts.borrow_mut().push(Act::Nexus(NexusAct::Add));
                    }
                })
                .show(ui, |ui| {
                    Kv::new(items).show(ui);
                    if ttw_missing {
                        Notice::new(NoticeKind::Warn, ML_ADD_NEEDS_TTW)
                            .icon(IconName::Ttw)
                            .inline(true)
                            .show(ui);
                    }
                    Seg::new(
                        &mut here,
                        [
                            Opt::new(NEW, ML_NEW_PROFILE),
                            Opt::new(HERE, ML_ADD_TO.replace("{profile}", &profile)),
                        ],
                        ML_ADD_AS,
                    )
                    .caption(ML_ADD_AS)
                    .show(ui);
                    if new_profile {
                        let mut field = Field::new(
                            egui::Id::unique("mod-lists-nexus-name"),
                            &mut add.profile_name,
                            ML_PROFILE_NAME,
                        )
                        .max(60);
                        if let Some(text) = name_error {
                            field = field.error(text);
                        }
                        field.show(ui);
                    }
                    if let Some(why) = &failure {
                        Notice::new(NoticeKind::Err, ML_NEXUS_CHECK_FAILED.what)
                            .details(why.clone())
                            .inline(true)
                            .show(ui);
                    }
                    Text::new()
                        .spacing(Spacing::Block)
                        .text(ML_ADD_NOTE)
                        .show(ui);
                });
            add.new_profile = here == NEW;
            if out.close {
                acts.borrow_mut().push(Act::Nexus(NexusAct::Cancel));
            }
            return;
        }
        if add.checking {
            let out = Dialog::new(ML_CHECKING)
                .size(Size::Wide)
                .closable(true)
                .actions(|ui| {
                    if Button::new()
                        .kind(ButtonKind::Ghost)
                        .label(ML_CANCEL)
                        .show(ui)
                        .clicked()
                    {
                        acts.borrow_mut().push(Act::Nexus(NexusAct::Cancel));
                    }
                })
                .show(ui, |ui| {
                    Status::new()
                        .kind(StatusKind::Run)
                        .label(ML_ASKING_NEXUS)
                        .show(ui);
                    Bar::new().tone(BarTone::Ind).show(ui);
                    Text::new()
                        .spacing(Spacing::Block)
                        .text(ML_CHECKING_SUB)
                        .show(ui);
                });
            if out.close {
                acts.borrow_mut().push(Act::Nexus(NexusAct::Cancel));
            }
            return;
        }
        let ready = !add.link.trim().is_empty();
        let failure = add.failure.clone();
        let out = Dialog::new(ML_NEXUS_ADD)
            .size(Size::Wide)
            .closable(true)
            .actions(|ui| {
                if Button::new()
                    .kind(ButtonKind::Ghost)
                    .label(ML_CANCEL)
                    .show(ui)
                    .clicked()
                {
                    acts.borrow_mut().push(Act::Nexus(NexusAct::Cancel));
                }
                if Button::new()
                    .kind(ButtonKind::Primary)
                    .label(ML_CHECK)
                    .dis(!ready)
                    .show(ui)
                    .clicked()
                {
                    acts.borrow_mut().push(Act::Nexus(NexusAct::Check));
                }
            })
            .show(ui, |ui| {
                Text::new()
                    .spacing(Spacing::Block)
                    .text(ML_NEXUS_ASK)
                    .show(ui);
                Field::new(
                    egui::Id::unique("mod-lists-nexus-link"),
                    &mut add.link,
                    ML_LINK,
                )
                .icon(IconName::Link)
                .hint(ML_LINK_HINT)
                .show(ui);
                if let Some(why) = &failure {
                    Notice::new(NoticeKind::Err, ML_NEXUS_CHECK_FAILED.what)
                        .details(why.clone())
                        .inline(true)
                        .show(ui);
                }
            });
        if out.close {
            acts.borrow_mut().push(Act::Nexus(NexusAct::Cancel));
        }
    }

    /// The Export profile… dialog: what goes in and what stays out, the name, who it is made for, where it is saved.
    #[allow(clippy::too_many_lines)] // one dialog: what goes in, the name, who it is for, where it is saved
    pub(super) fn export_dialog(&mut self, ui: &mut egui::Ui, snap: &Snapshot) {
        let Some(form) = self.export.as_mut() else {
            return;
        };
        let acts = &self.acts;
        let d = &snap.dialogs;
        let ready =
            !form.name.trim().is_empty() && form.folder.is_some() && !form.picking && !d.exporting;
        let label = if d.exporting {
            ML_EXPORTING
        } else {
            ML_EXPORT_SAVE
        };
        let folder = form
            .folder
            .as_ref()
            .map_or_else(String::new, |f| f.display().to_string());
        let mut made_for = if form.ttw { WITH_TTW } else { VANILLA }.to_owned();
        // A dialog too narrow for the tags beside the name has them under it.
        let narrow = ui.available_width() < 640.0;
        let rows = RowParts {
            tags: (!narrow).then_some(Track::MaxContent),
            ..RowParts::default()
        };
        let save = RowParts {
            acts: Some(Track::MaxContent),
            ..RowParts::default()
        };
        let title = ML_EXPORT_FOR.replace("{profile}", &d.profile);
        let out = Dialog::new(title)
            .size(Size::Wide)
            .closable(true)
            .actions(|ui| {
                if Button::new()
                    .kind(ButtonKind::Ghost)
                    .label(ML_CANCEL)
                    .show(ui)
                    .clicked()
                {
                    acts.borrow_mut().push(Act::Export(ExportAct::Cancel));
                }
                if Button::new()
                    .kind(ButtonKind::Primary)
                    .icon(IconName::Up)
                    .label(label)
                    .dis(!ready)
                    .show(ui)
                    .clicked()
                {
                    acts.borrow_mut().push(Act::Export(ExportAct::Export));
                }
            })
            .show(ui, |ui| {
                Rows::new().spaced(true).show(ui, |ui| {
                    let goes_in = |ui: &mut egui::Ui| {
                        for tag in [
                            ML_MODS_ORDER,
                            ML_ENABLED_STATE,
                            ML_PLUGIN_NAMES,
                            ML_NEXUS_IDS,
                        ] {
                            Tag::new(tag).show(ui);
                        }
                    };
                    let stays_out = |ui: &mut egui::Ui| {
                        for tag in [ML_MOD_FILES, ML_GAME_FILES] {
                            Status::new().kind(StatusKind::Ok).label(tag).show(ui);
                        }
                    };
                    let first = UiRow::new().parts(rows.clone()).name(ML_GOES_IN);
                    let second = UiRow::new()
                        .parts(rows.clone())
                        .name(ML_STAYS_OUT)
                        .last(true);
                    if narrow {
                        first
                            .extra(|ui| {
                                ui.horizontal_wrapped(goes_in);
                            })
                            .show(ui);
                        second
                            .extra(|ui| {
                                ui.horizontal_wrapped(stays_out);
                            })
                            .show(ui);
                    } else {
                        first.tags_slot(goes_in).show(ui);
                        second.tags_slot(stays_out).show(ui);
                    }
                });
                Field::new(
                    egui::Id::unique("mod-lists-export-name"),
                    &mut form.name,
                    ML_EXPORT_NAME,
                )
                .max(60)
                .show(ui);
                Seg::new(
                    &mut made_for,
                    [
                        Opt::new(VANILLA, ML_NEW_VEGAS),
                        Opt::new(WITH_TTW, ML_WITH_TTW),
                    ],
                    ML_MADE_FOR,
                )
                .caption(ML_MADE_FOR)
                .show(ui);
                Rows::new().spaced(true).show(ui, |ui| {
                    UiRow::new()
                        .parts(save)
                        .name(ML_SAVE_TO)
                        .last(true)
                        .acts_slot(|ui| {
                            Path::new(folder.clone()).show(ui);
                            if Button::new()
                                .kind(ButtonKind::Ghost)
                                .sm(true)
                                .icon(IconName::Folder)
                                .label(ML_CHOOSE)
                                .dis(form.picking)
                                .show(ui)
                                .clicked()
                            {
                                acts.borrow_mut().push(Act::Export(ExportAct::Choose));
                            }
                        })
                        .show(ui);
                });
            });
        form.ttw = made_for == WITH_TTW;
        if out.close {
            acts.borrow_mut().push(Act::Export(ExportAct::Cancel));
        }
    }
}
