// SPDX-License-Identifier: GPL-3.0-only
//! The Mod Organizer 2 import of the setup wizard's profile step (demo 147-154): the banner, the dialog with its five
//! screens (pick the folder and the profile, importing, the files disagree, the import stopped, imported), and the
//! facts it reads from the MO2 folder. The import itself is `raul import-mo2`, which only reads MO2.

use crate::icons::{self, Icon};
use crate::theme::{self, Tokens};
use crate::widgets::{self, ButtonKind, Tone};
use eframe::egui::{self, RichText};
use raul_ui_model::job::JobId;
use raul_ui_model::pages::mo2::{Finding, Report};
use std::path::{Path, PathBuf};

/// The wizard's words for the import (the demo's wording).
pub(super) const BANNER_TITLE: &str = "Coming from Mod Organizer 2?";
pub(super) const BANNER_BODY: &str = "Import one of its profiles. MO2 is only read.";
pub(super) const BANNER_BUTTON: &str = "Import a profile…";
pub(super) const CHANGE: &str = "Change";
const DIALOG_TITLE: &str = "Import from Mod Organizer 2";
const FORM_LEAD: &str = "Pick your Mod Organizer 2 folder. It is only read: nothing in it changes.";
const NO_FOLDER: &str = "No folder yet";
const BROWSE: &str = "Browse…";
const PROFILE_LABEL: &str = "Profile";
const COPY_NAME: &str = "Copy every file";
const COPY_ABOUT: &str = "Off: files are hard-linked where they can be, so they take no extra space. On: every file is copied.";
const NOTHING_IMPORTED: &str = "Nothing was imported";
const CANCELLED: &str = "You cancelled it. Nothing was kept.";
const IMPORT: &str = "Import";
const CANCEL: &str = "Cancel";
const BUSY_TITLE: &str = "Importing from Mod Organizer 2";
const BUSY_NOTE: &str = "MO2 is only read. If a step fails, the new Instance is removed again.";
const DISAGREE_TITLE: &str = "The profile files disagree";
const DISAGREE_HEAD: &str = "Nothing was written";
const DISAGREE_BODY: &str =
    "Fix these in Mod Organizer 2, or pick another profile, then try again.";
const FAILED_TITLE: &str = "The import stopped";
const KEPT_NOTHING: &str = "Nothing was kept";
const BACK: &str = "Back";
const LEFT_OUT: &str = "Left out or not mapped";
const MO2_UNCHANGED: &str = "Setup continues with this profile. MO2 was not changed.";
const USE: &str = "Use this profile";
const PLACE_FAILED: &str = "The imported Instance could not be put in place: ";

/// Which screen the dialog shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(super) enum Stage {
    /// Pick the folder and the profile.
    #[default]
    Form,
    /// `raul import-mo2` runs.
    Busy,
    /// The profile files contradict each other; nothing was written.
    Disagree,
    /// A step failed, or the Instance could not be put in place; nothing was kept.
    Failed,
    /// The profile was imported.
    Done,
}

/// What the person chose in the dialog, for the wizard to act on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Act {
    /// Open the folder dialog.
    Browse,
    /// Start the import.
    Import,
    /// Close the form: nothing was started.
    Close,
    /// Stop the import that runs.
    Stop,
    /// Back to the form.
    Back,
    /// Use the imported profile.
    Use,
}

/// A profile used from Mod Organizer 2, for the banner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Chosen {
    /// Its name.
    pub profile: String,
    /// The Mod folders mirrored.
    pub mods: usize,
    /// The enabled Mods.
    pub enabled: usize,
}

/// The dialog's state and what it was asked to use.
#[derive(Debug, Default)]
pub(super) struct Mo2Flow {
    /// Whether the dialog is open.
    pub open: bool,
    /// The screen.
    pub stage: Stage,
    /// The MO2 folder picked.
    pub folder: Option<PathBuf>,
    /// The profiles that folder has.
    pub profiles: Vec<String>,
    /// The profile to import.
    pub profile: Option<String>,
    /// Copy every file instead of hard-linking.
    pub copy: bool,
    /// Why nothing was imported, as a banner on the form.
    pub error: Option<String>,
    /// The import that runs.
    pub job: Option<JobId>,
    /// Where the profile files disagree.
    pub findings: Vec<Finding>,
    /// Why the import stopped.
    pub failed: String,
    /// What the import made.
    pub report: Option<Report>,
    /// The folder the import was made in, until the profile is used or the dialog is closed.
    pub staged: Option<PathBuf>,
    /// The profile used from MO2.
    pub chosen: Option<Chosen>,
}

impl Mo2Flow {
    /// The dialog on its form, with what was picked kept.
    pub fn open_form(&mut self) {
        self.open = true;
        self.stage = Stage::Form;
        self.error = None;
    }

    /// Whether the import can start.
    pub fn ready(&self) -> bool {
        self.folder.is_some() && !self.profiles.is_empty() && self.profile.is_some()
    }

    /// Reads the folder picked: its profiles, and the one MO2 has selected (or the only one).
    pub fn pick(&mut self, folder: &Path) {
        self.folder = Some(folder.to_path_buf());
        self.error = None;
        match facts_of(folder) {
            Ok((profiles, selected)) => {
                self.profile = selected.or_else(|| profiles.first().cloned());
                self.profiles = profiles;
            }
            Err(why) => {
                self.profiles.clear();
                self.profile = None;
                self.error = Some(why);
            }
        }
    }
}

/// The profiles of an MO2 folder and the one it has selected, as the import reads them; the reason when it is not
/// an MO2 instance or has no profile.
fn facts_of(folder: &Path) -> Result<(Vec<String>, Option<String>), String> {
    let mo2 = nvmod_formats::Mo2Instance::open(folder).map_err(|e| e.to_string())?;
    let profiles = mo2.profile_names().map_err(|e| e.to_string())?;
    if profiles.is_empty() {
        return Err("The MO2 instance has no profile.".to_owned());
    }
    let selected = mo2.selected_profile.filter(|p| profiles.contains(p));
    Ok((profiles, selected))
}

/// The last part of a path, for the row's name.
fn name_of(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |n| n.to_string_lossy().into_owned(),
    )
}

/// The words of `n` things: `1 mod folder`, `3 mod folders`.
fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// A banner inside the dialog (`.banner` on `raise2`): a tile with the mark, a title and a line.
fn banner(ui: &mut egui::Ui, t: &Tokens, icon: Icon, tone: Tone, title: &str, body: &str) {
    crate::blocks::sunk_card(ui, t, |ui| {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(
                egui::vec2(crate::layout::TILE, crate::layout::TILE),
                egui::Sense::hover(),
            );
            ui.painter()
                .circle_filled(rect.center(), crate::layout::TILE / 2.0, t.raise.color());
            let colour = match tone {
                Tone::Ok => t.ok,
                Tone::Warn => t.warn,
                Tone::Err => t.err,
                _ => t.info,
            };
            icons::paint(
                ui.painter(),
                egui::Rect::from_center_size(rect.center(), egui::vec2(22.0, 22.0)),
                icon,
                colour.color(),
            );
            ui.vertical(|ui| {
                ui.label(RichText::new(title).font(egui::FontId::new(
                    theme::base(ui.ctx()),
                    egui::FontFamily::Name(theme::SEMIBOLD.into()),
                )));
                ui.add(egui::Label::new(RichText::new(body).color(t.muted.color())).wrap());
            });
        });
    });
}

/// The findings as rows: the subject, its severity at the right, and under it what was found and its code.
fn findings(ui: &mut egui::Ui, t: &Tokens, list: &[Finding]) {
    egui::ScrollArea::vertical()
        .max_height(200.0)
        .show(ui, |ui| {
            for f in list {
                widgets::row_frame(ui, false, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(&f.subject).font(egui::FontId::new(
                            theme::base(ui.ctx()),
                            egui::FontFamily::Name(theme::SEMIBOLD.into()),
                        )));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            let (tone, icon) = match f.severity_word() {
                                "Error" => (Tone::Err, Icon::Err),
                                "Warning" => (Tone::Warn, Icon::Warn),
                                _ => (Tone::Info, Icon::Info),
                            };
                            let _ = widgets::tag_icon(ui, tone, Some(icon), f.severity_word());
                        });
                    });
                    ui.add(
                        egui::Label::new(
                            RichText::new(format!("{} ", f.message))
                                .size(widgets::sizes::ROW_SUB_SIZE)
                                .color(t.muted.color()),
                        )
                        .wrap(),
                    );
                    ui.add(egui::Label::new(
                        RichText::new(&f.code)
                            .monospace()
                            .size(widgets::sizes::ROW_SUB_SIZE)
                            .color(t.muted.color()),
                    ));
                });
            }
        });
}

/// The form: the folder, the profile, Copy every file and why nothing was imported.
fn form(ui: &mut egui::Ui, t: &Tokens, flow: &mut Mo2Flow, picker_open: bool) -> Option<Act> {
    let mut act = None;
    ui.add(egui::Label::new(RichText::new(FORM_LEAD).color(t.muted.color())).wrap());
    ui.add_space(12.0);
    widgets::row_frame(ui, false, |ui| {
        ui.horizontal(|ui| {
            icons::show(ui, Icon::Folder, 18.0, t.text.color());
            ui.vertical(|ui| match &flow.folder {
                Some(f) => {
                    ui.label(RichText::new(name_of(f)).font(egui::FontId::new(
                        theme::base(ui.ctx()),
                        egui::FontFamily::Name(theme::SEMIBOLD.into()),
                    )));
                    ui.add(
                        egui::Label::new(
                            RichText::new(f.display().to_string())
                                .monospace()
                                .size(widgets::sizes::ROW_SUB_SIZE)
                                .color(t.muted.color()),
                        )
                        .truncate(),
                    );
                }
                None => {
                    ui.label(RichText::new(NO_FOLDER).color(t.muted.color()));
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let pick = ui
                    .add_enabled_ui(!picker_open, |ui| {
                        widgets::button_icon(ui, ButtonKind::Ghost, Some(Icon::Folder), BROWSE)
                    })
                    .inner;
                if pick.clicked() {
                    act = Some(Act::Browse);
                }
            });
        });
    });
    if flow.profiles.len() > 1 {
        ui.add_space(8.0);
        ui.label(RichText::new(PROFILE_LABEL).color(t.muted.color()));
        let shown = flow.profile.clone().unwrap_or_default();
        egui::ComboBox::from_id_salt("mo2-profile")
            .selected_text(shown)
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                for name in flow.profiles.clone() {
                    let on = flow.profile.as_deref() == Some(name.as_str());
                    if ui.selectable_label(on, &name).clicked() {
                        flow.profile = Some(name);
                    }
                }
            });
    }
    ui.add_space(8.0);
    widgets::row_frame(ui, false, |ui| {
        ui.horizontal(|ui| {
            widgets::checkbox(ui, &mut flow.copy, COPY_NAME);
            ui.vertical(|ui| {
                ui.label(RichText::new(COPY_NAME).font(egui::FontId::new(
                    theme::base(ui.ctx()),
                    egui::FontFamily::Name(theme::SEMIBOLD.into()),
                )));
                ui.add(
                    egui::Label::new(
                        RichText::new(COPY_ABOUT)
                            .size(widgets::sizes::ROW_SUB_SIZE)
                            .color(t.muted.color()),
                    )
                    .wrap(),
                );
            });
        });
    });
    if let Some(why) = &flow.error {
        ui.add_space(10.0);
        banner(ui, t, Icon::Err, Tone::Err, NOTHING_IMPORTED, why);
    }
    act
}

/// The buttons under the dialog, right to left: `(primary, secondary)`; `None` leaves that one out.
fn buttons(
    ui: &mut egui::Ui,
    t: &Tokens,
    primary: Option<(&str, Option<Icon>, bool, Act)>,
    secondary: Option<(&str, Act)>,
) -> Option<Act> {
    let mut act = None;
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        if let Some((label, icon, enabled, what)) = primary {
            let b = ui
                .add_enabled_ui(enabled, |ui| {
                    widgets::button_icon(ui, ButtonKind::Primary, icon, label)
                })
                .inner;
            if b.clicked() {
                act = Some(what);
            }
        }
        if let Some((label, what)) = secondary {
            let cancel = egui::Button::new(
                RichText::new(label)
                    .color(t.muted.color())
                    .family(egui::FontFamily::Name(theme::SEMIBOLD.into())),
            )
            .frame(false)
            .min_size(egui::vec2(0.0, 40.0));
            if ui
                .scope(|ui| {
                    ui.spacing_mut().button_padding.x = 18.0;
                    ui.add(cancel)
                })
                .inner
                .clicked()
            {
                act = Some(what);
            }
        }
    });
    act
}

/// Draws the dialog over the page and says what the person chose.
#[allow(clippy::too_many_lines)]
pub(super) fn show(
    ctx: &egui::Context,
    t: &Tokens,
    flow: &mut Mo2Flow,
    picker_open: bool,
) -> Option<Act> {
    if !flow.open {
        return None;
    }
    let mut act = None;
    let frame = egui::Frame::new()
        .fill(t.raise.color())
        .corner_radius(20)
        .inner_margin(egui::Margin::symmetric(22, 20))
        .shadow(egui::Shadow {
            offset: [0, 12],
            blur: 40,
            spread: 0,
            color: egui::Color32::from_black_alpha(150),
        });
    let title = match flow.stage {
        Stage::Form => DIALOG_TITLE.to_owned(),
        Stage::Busy => BUSY_TITLE.to_owned(),
        Stage::Disagree => DISAGREE_TITLE.to_owned(),
        Stage::Failed => FAILED_TITLE.to_owned(),
        Stage::Done => format!(
            "Profile {} imported",
            flow.report.as_ref().map_or("", |r| r.profile.as_str())
        ),
    };
    let response = egui::Modal::new(egui::Id::unique("setup-mo2"))
        .frame(frame)
        .backdrop_color(egui::Color32::from_black_alpha(140))
        .show(ctx, |ui| {
            ui.set_width(476.0_f32.min(ui.ctx().content_rect().width() - 70.0));
            ui.add(
                egui::Label::new(
                    RichText::new(&title)
                        .text_style(theme::title_style())
                        .size(theme::base(ctx) * 1.25),
                )
                .wrap(),
            );
            ui.add_space(6.0);
            match flow.stage {
                Stage::Form => {
                    act = form(ui, t, flow, picker_open);
                    ui.add_space(12.0);
                    let ready = flow.ready();
                    let chosen = buttons(
                        ui,
                        t,
                        Some((IMPORT, Some(Icon::Dl), ready, Act::Import)),
                        Some((CANCEL, Act::Close)),
                    );
                    act = chosen.or(act);
                }
                Stage::Busy => {
                    ui.horizontal(|ui| {
                        icons::paint_turned(
                            ui.painter(),
                            egui::Rect::from_min_size(
                                ui.cursor().min + egui::vec2(0.0, 2.0),
                                egui::vec2(18.0, 18.0),
                            ),
                            Icon::Refresh,
                            t.accent.color(),
                            widgets::spin_angle(ui),
                        );
                        ui.add_space(24.0);
                        ui.label(RichText::new(BUSY_TITLE).font(egui::FontId::new(
                            theme::base(ui.ctx()),
                            egui::FontFamily::Name(theme::SEMIBOLD.into()),
                        )));
                    });
                    ui.add_space(8.0);
                    let _ = widgets::progress(ui, None);
                    ui.add_space(8.0);
                    ui.add(
                        egui::Label::new(RichText::new(BUSY_NOTE).color(t.muted.color())).wrap(),
                    );
                    ui.add_space(12.0);
                    act = buttons(ui, t, None, Some((CANCEL, Act::Stop)));
                }
                Stage::Disagree => {
                    banner(ui, t, Icon::Err, Tone::Err, DISAGREE_HEAD, DISAGREE_BODY);
                    ui.add_space(10.0);
                    findings(ui, t, &flow.findings);
                    ui.add_space(12.0);
                    act = buttons(ui, t, Some((BACK, None, true, Act::Back)), None);
                }
                Stage::Failed => {
                    banner(ui, t, Icon::Err, Tone::Err, KEPT_NOTHING, &flow.failed);
                    ui.add_space(12.0);
                    act = buttons(ui, t, Some((BACK, None, true, Act::Back)), None);
                }
                Stage::Done => {
                    if let Some(r) = &flow.report {
                        banner(
                            ui,
                            t,
                            Icon::Ok,
                            Tone::Ok,
                            &format!(
                                "{}, {} on",
                                plural(r.mods, "mod folder", "mod folders"),
                                r.enabled_mods.len()
                            ),
                            &format!(
                                "{} in the load order, {} active · {} hard-linked, {} copied",
                                plural(r.load_order.len(), "plugin", "plugins"),
                                r.plugins.len(),
                                r.linked,
                                r.copied
                            ),
                        );
                        if !r.unmapped.is_empty() {
                            ui.add_space(10.0);
                            ui.label(RichText::new(LEFT_OUT).color(t.muted.color()));
                            ui.add_space(6.0);
                            findings(ui, t, &r.unmapped);
                        }
                    }
                    ui.add_space(8.0);
                    ui.label(RichText::new(MO2_UNCHANGED).color(t.muted.color()));
                    ui.add_space(12.0);
                    act = buttons(ui, t, Some((USE, Some(Icon::Check), true, Act::Use)), None);
                }
            }
        });
    if act.is_none() && response.should_close() {
        act = Some(match flow.stage {
            Stage::Busy => Act::Stop,
            Stage::Disagree | Stage::Failed => Act::Back,
            // A closed result is not used: what was made is removed.
            Stage::Form | Stage::Done => Act::Close,
        });
    }
    act
}

/// A dialog in the state of the demo's screens, for the pictures of the page fixtures. The folders and names are
/// made up for the picture; nothing is read from disk.
pub(super) fn picture(screen: &str) -> Mo2Flow {
    let finding = |code: &str, severity: &str, subject: &str, message: &str| Finding {
        code: code.to_owned(),
        severity: severity.to_owned(),
        subject: subject.to_owned(),
        message: message.to_owned(),
    };
    let mut flow = Mo2Flow {
        open: true,
        folder: Some(PathBuf::from("/modding/MO2 New Vegas")),
        profiles: vec!["Default".to_owned(), "Hardcore".to_owned()],
        profile: Some("Default".to_owned()),
        ..Mo2Flow::default()
    };
    match screen {
        "error" => {
            flow.folder = Some(PathBuf::from("/home/player/Documents"));
            flow.profiles.clear();
            flow.profile = None;
            flow.error = Some(
                "/home/player/Documents is not a Mod Organizer 2 instance (no ModOrganizer.ini)."
                    .to_owned(),
            );
        }
        "busy" => flow.stage = Stage::Busy,
        "disagree" => {
            flow.stage = Stage::Disagree;
            flow.findings = vec![
                finding(
                    "import.plugin-not-in-loadorder",
                    "error",
                    "example-plugin.esp",
                    "plugins.txt activates this plugin, but loadorder.txt does not list it",
                ),
                finding(
                    "import.order-differs",
                    "error",
                    "example-patch.esp",
                    "plugins.txt and loadorder.txt order the active plugins differently here",
                ),
            ];
        }
        "failed" => {
            flow.stage = Stage::Failed;
            "there is not enough space for the copy. The new Instance was removed again."
                .clone_into(&mut flow.failed);
        }
        "done" => {
            flow.stage = Stage::Done;
            flow.report = Some(Report {
                instance: "/s/instance.mo2-import".to_owned(),
                profile: "Default".to_owned(),
                enabled_mods: vec!["Example mod 1".to_owned(), "Example mod 2".to_owned()],
                plugins: vec!["example.esp".to_owned()],
                load_order: vec!["example.esp".to_owned(), "example-patch.esp".to_owned()],
                mods: 3,
                linked: 120,
                copied: 0,
                unmapped: vec![
                    finding(
                        "import.profile-file-not-imported",
                        "info",
                        "settings.ini",
                        "a profile file nvmod does not use yet; it stays in the MO2 instance",
                    ),
                    finding(
                        "import.mod-folder-missing",
                        "warning",
                        "Example mod 3",
                        "listed in modlist.txt but has no folder in the MO2 mods folder; not imported",
                    ),
                ],
            });
        }
        "used" => {
            flow.open = false;
            flow.chosen = Some(Chosen {
                profile: "Default".to_owned(),
                mods: 3,
                enabled: 2,
            });
        }
        _ => {}
    }
    flow
}

/// What the form says after the import was stopped.
pub(super) fn cancelled_text() -> &'static str {
    CANCELLED
}

/// What it says when the imported Instance could not be put in place.
pub(super) fn place_failed(why: &str) -> String {
    format!("{PLACE_FAILED}{why}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mo2(root: &Path, profiles: &[&str], selected: Option<&str>) {
        let game = nvmod_testkit::TempDir::new("setup-mo2-game");
        let mut builder = nvmod_testkit::Mo2Builder::new(game.path());
        for p in profiles {
            builder = builder.profile(p, &[], &[]);
        }
        if let Some(s) = selected {
            builder = builder.selected(s);
        }
        builder.write(root);
    }

    #[test]
    fn a_folder_that_is_not_an_mo2_instance_says_so() {
        let dir = nvmod_testkit::TempDir::new("setup-mo2");
        let mut flow = Mo2Flow::default();
        flow.pick(dir.path());
        assert!(flow.error.is_some() && !flow.ready());
    }

    #[test]
    fn the_profiles_are_listed_and_the_selected_one_is_offered() {
        let dir = nvmod_testkit::TempDir::new("setup-mo2");
        mo2(dir.path(), &["Default", "Hardcore"], Some("Hardcore"));
        let mut flow = Mo2Flow::default();
        flow.pick(dir.path());
        assert_eq!(flow.profiles.len(), 2);
        assert_eq!(flow.profile.as_deref(), Some("Hardcore"));
        assert!(flow.ready() && flow.error.is_none());
    }

    #[test]
    fn an_instance_without_a_profile_is_not_ready_and_says_why() {
        let dir = nvmod_testkit::TempDir::new("setup-mo2");
        mo2(dir.path(), &[], None);
        let mut flow = Mo2Flow::default();
        flow.pick(dir.path());
        assert!(!flow.ready());
        assert!(flow.error.is_some());
    }

    #[test]
    fn the_words_follow_the_count() {
        assert_eq!(plural(1, "mod folder", "mod folders"), "1 mod folder");
        assert_eq!(plural(41, "mod folder", "mod folders"), "41 mod folders");
    }
}
