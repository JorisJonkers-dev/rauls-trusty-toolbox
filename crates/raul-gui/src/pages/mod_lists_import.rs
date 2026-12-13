// SPDX-License-Identifier: GPL-3.0-only
//! Import and export on the Mod lists tab (ADR-0023, #690): a file is picked (Browse, a typed path, or dropped on the
//! window), checked by `raul modlist check`, previewed, and kept in My lists with `raul modlist import` (the Instance's
//! `lists` folder), or installed from there. A profile is written as a list with `raul modlist export`; a list of My
//! lists is taken out with `raul modlist remove`. Nothing here reads a file itself: the commands do.

use super::PageCx;
use super::home::Mark;
use super::settings::{Pending, failure_of, start};
use crate::blocks;
use crate::icons::Icon;
use crate::picker::{Ask, Reply};
use crate::theme::Tokens;
use crate::widgets::{self, ButtonKind, Tone};
use eframe::egui::{self, RichText};
use raul_ui_model::pages::mod_lists::{
    self as model, Dup, Exported, ListDoc, Made, Refusal, Summary, Where,
};
use raul_ui_service::Output;

crate::texts!(TEXTS {
    MLI_IMPORT_TITLE = "Import a Mod list";
    MLI_IMPORT_BODY = "Pick a TOML file, or drop one here.";
    MLI_PATH_HINT = "Path of the file";
    MLI_BROWSE = "Browse…";
    MLI_DROP = "Drop a .toml file here";
    MLI_CHECK = "Check";
    MLI_CANCEL = "Cancel";
    MLI_CHECKING = "Reading {file}";
    MLI_CHECKING_NOTE = "Nothing changes until you choose.";
    MLI_PICK_ANOTHER = "Pick another";
    MLI_CLOSE = "Close";
    MLI_COPY = "Copy details";
    MLI_BACK = "Back";
    MLI_KEEP = "Keep in My lists";
    MLI_INSTALL_NOW = "Install now…";
    MLI_KEEPING = "Keeping {name}";
    MLI_P_MODS = "Mods";
    MLI_P_MODS_VALUE = "{n}";
    MLI_P_MODS_GROUPS = "{n} in {g} groups";
    MLI_P_MODS_GROUP = "{n} in 1 group";
    MLI_P_FROM = "Where from";
    MLI_P_NOTHING = "Nothing to get";
    MLI_P_OFF = "Switched off";
    MLI_P_HAVE = "In {profile} already";
    MLI_NEEDS_TTW = "It needs Tale of Two Wastelands";
    MLI_NEEDS_TTW_BODY = "Add TTW first to install it. You can keep it in My lists now.";
    MLI_DUP_TITLE = "“{name}” is already in the Toolbox";
    MLI_DUP_BUNDLED = "It comes with the Toolbox. Keep both.";
    MLI_DUP_OWN = "Replace the old one, or keep both.";
    MLI_REPLACE = "Replace it";
    MLI_BOTH = "Keep both";
    MLI_NOTHING_CHANGED = "Nothing has changed yet. It is kept in My lists either way.";
    MLI_EXPORT_TITLE = "Export {profile} as a Mod list";
    MLI_GOES_IN = "What goes in";
    MLI_STAYS_OUT = "What stays out";
    MLI_T_MODS_ORDER = "Mods and order";
    MLI_T_ON = "Which are on";
    MLI_T_PLUGINS = "Plugin names";
    MLI_T_NEXUS = "Nexus ids";
    MLI_T_MOD_FILES = "Mod files";
    MLI_T_GAME_FILES = "Game files";
    MLI_NAME_LABEL = "Name of the list";
    MLI_MADE_FOR = "Made for";
    MLI_NEW_VEGAS = "New Vegas";
    MLI_WITH_TTW = "With TTW";
    MLI_SAVE_TO = "Save to";
    MLI_CHOOSE = "Choose…";
    MLI_NO_FOLDER = "Choose a folder to save it in.";
    MLI_FOLDER_HINT = "Folder to save it in";
    MLI_EXPORT = "Export";
    MLI_EXPORTING = "Writing the list";
    MLI_SAVED_BODY = "{n} mods. Only references are in it, never a mod file.";
    MLI_SAVED_ONE = "1 mod. Only references are in it, never a mod file.";
    MLI_BY_HAND = "{n} mods are listed “by hand”: they have no Nexus id.";
    MLI_BY_HAND_ONE = "1 mod is listed “by hand”: it has no Nexus id.";
    MLI_ADD_TO_MINE = "Add to My lists";
    MLI_DONE = "Done";
    MLI_IMPORT_LIST = "Import list…";
    MLI_EXPORT_PROFILE = "Export profile…";
    MLI_IMPORT_A_LIST = "Import a list…";
    MLI_REMOVE = "Remove list…";
    MLI_REMOVE_TITLE = "Remove “{name}”?";
    MLI_REMOVE_BODY = "The list leaves My lists. Mods you installed from it stay installed.";
    MLI_REMOVE_ACTION = "Remove list";
    MLI_IN_MINE = "{name} is in My lists";
    MLI_REMOVED = "List removed. Installed mods stay.";
});

crate::errors!(ERRORS {
    MLI_IMPORT_FAILED = (
        "The list was not kept",
        "Nothing changed. The line below says why."
    );
    MLI_EXPORT_FAILED = (
        "The list was not exported",
        "Nothing changed. The line below says why."
    );
    MLI_REMOVE_FAILED = (
        "The list was not removed",
        "Nothing changed. The line below says why."
    );
});

const IMPORT_TAG: &str = "mod-list-import";
const EXPORT_TAG: &str = "mod-list-export";
/// The id of the dialog that asks before a list of My lists is removed.
pub const REMOVE_DIALOG: &str = "mod-list-remove";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Job {
    Check,
    FilePlan,
    Keep,
    Export,
    Remove,
}

/// The card the tab shows above its lists.
#[derive(Debug, Clone, Default)]
pub enum Panel {
    /// None.
    #[default]
    None,
    /// A file is asked for.
    Pick,
    /// A file is being read.
    Checking {
        /// Its name.
        file: String,
    },
    /// The file is not a Mod list.
    Refused {
        /// Its name.
        file: String,
        /// Why.
        refusal: Refusal,
    },
    /// The file is a Mod list; what the person chooses to do with it.
    Preview {
        /// The file's path.
        path: String,
        /// What is in it.
        list: ListDoc,
        /// How many of its Mods the profile has already, once the plan was read.
        have: Option<usize>,
        /// Whether it needs Tale of Two Wastelands that the profile lacks.
        needs_ttw: bool,
    },
    /// The list is being kept.
    Keeping {
        /// Its name.
        name: String,
    },
    /// The export form.
    Export,
    /// The export is being written.
    Exporting,
    /// The export is written.
    Exported(Exported),
}

/// What the tab has to do after a command of this part ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Done {
    /// A list is in My lists now; open it when `open`.
    Kept {
        /// Its id.
        id: String,
        /// Its name.
        name: String,
        /// Whether to open its plan.
        open: bool,
    },
    /// A list was removed from My lists.
    Removed,
}

/// Import, export and removal.
#[derive(Debug, Default)]
pub struct Io {
    pub(super) panel: Panel,
    pending: Pending<Job>,
    path_text: String,
    name_text: String,
    dir_text: String,
    made: Made,
    dup: Dup,
    open_after: bool,
    problem: Option<(crate::catalogue::ErrorText, String)>,
}

impl Io {
    /// The tab with a panel open, as a fixture shows it.
    pub fn with(panel: Panel) -> Io {
        let export = matches!(panel, Panel::Export);
        Io {
            panel,
            name_text: if export {
                "Default list".to_owned()
            } else {
                String::new()
            },
            dir_text: if export {
                "/home/player/Documents/Mod lists".to_owned()
            } else {
                String::new()
            },
            ..Io::default()
        }
    }

    /// Whether a card is open or a command of this part runs.
    pub fn busy(&self) -> bool {
        !matches!(self.panel, Panel::None) || !self.pending.is_empty()
    }

    /// Opens the card that asks for a file.
    pub fn start_import(&mut self) {
        self.panel = Panel::Pick;
        self.problem = None;
    }

    /// Opens the export form for the active profile.
    pub fn start_export(&mut self, cx: &PageCx<'_>) {
        let profile = cx.shell.active_profile.clone();
        self.name_text = format!("{profile} list");
        self.made = Made::Vanilla;
        self.dir_text = cx.shell.home.as_ref().map_or_else(String::new, |h| {
            h.join("Documents")
                .join("Mod lists")
                .to_string_lossy()
                .into_owned()
        });
        self.panel = Panel::Export;
        self.problem = None;
    }

    /// Takes a list out of My lists.
    pub fn remove(&mut self, cx: &mut PageCx<'_>, id: &str) {
        let Some(instance) = cx.shell.instance.clone() else {
            return;
        };
        match start(cx, &model::remove_command(id, &instance)) {
            Ok(job) => self.pending.add(Job::Remove, job),
            Err(e) => self.problem = Some((e, model::remove_command(id, &instance).shown())),
        }
    }

    fn check(&mut self, cx: &mut PageCx<'_>, path: &str) {
        match start(cx, &model::check_command(path)) {
            Ok(job) => {
                self.pending.add(Job::Check, job);
                self.panel = Panel::Checking {
                    file: file_name(path),
                };
                path.clone_into(&mut self.path_text);
            }
            Err(e) => self.problem = Some((e, model::check_command(path).shown())),
        }
    }

    fn keep(&mut self, cx: &mut PageCx<'_>, open: bool) {
        let (Panel::Preview { path, list, .. }, Some(instance)) =
            (&self.panel, cx.shell.instance.clone())
        else {
            return;
        };
        let (path, name) = (path.clone(), list.name.clone());
        self.open_after = open;
        self.begin_keep(cx, &path, &instance, &name, self.dup);
    }

    fn begin_keep(
        &mut self,
        cx: &mut PageCx<'_>,
        path: &str,
        instance: &str,
        name: &str,
        dup: Dup,
    ) {
        match start(cx, &model::import_command(path, instance, dup)) {
            Ok(job) => {
                self.pending.add(Job::Keep, job);
                self.panel = Panel::Keeping {
                    name: name.to_owned(),
                };
            }
            Err(e) => self.problem = Some((e, model::import_command(path, instance, dup).shown())),
        }
    }

    fn export(&mut self, cx: &mut PageCx<'_>) {
        let Some(instance) = cx.shell.instance.clone() else {
            return;
        };
        let file = std::path::Path::new(&self.dir_text)
            .join(format!("{}.toml", model::slug_of(&self.name_text)))
            .to_string_lossy()
            .into_owned();
        let profile = Some(cx.shell.active_profile.clone()).filter(|p| !p.is_empty());
        let command = model::export_command(
            &instance,
            profile.as_deref(),
            self.name_text.trim(),
            self.made,
            &file,
        );
        match start(cx, &command) {
            Ok(job) => {
                self.pending.add(Job::Export, job);
                self.panel = Panel::Exporting;
            }
            Err(e) => self.problem = Some((e, command.shown())),
        }
    }

    /// Takes in what the commands, the pickers and the window's dropped files brought; says what the tab does next.
    pub fn take(&mut self, cx: &mut PageCx<'_>, lists: &[Summary]) -> Vec<Done> {
        let mut done = Vec::new();
        if let Some(Reply::Chosen(path)) = cx.shell.picker.take(IMPORT_TAG) {
            self.check(cx, &path.to_string_lossy());
        }
        if let Some(Reply::Chosen(dir)) = cx.shell.picker.take(EXPORT_TAG) {
            self.dir_text = dir.to_string_lossy().into_owned();
        }
        let dropped = cx.repaint.as_ref().and_then(|ctx| {
            ctx.input(|i| {
                i.raw
                    .dropped_files
                    .iter()
                    .map(|f| f.path().to_path_buf())
                    .next()
            })
        });
        if let Some(path) = dropped
            && matches!(
                self.panel,
                Panel::None | Panel::Pick | Panel::Refused { .. }
            )
            && self.pending.is_empty()
        {
            self.check(cx, &path.to_string_lossy());
        }
        for (job, result) in self.pending.finished(cx.jobs) {
            match job {
                Job::Check => self.checked(cx, &result),
                Job::FilePlan => self.planned(&result, lists),
                Job::Keep => match result_of(&result, model::parse_import) {
                    Ok(kept) => {
                        self.panel = Panel::None;
                        cx.shell.status = Some(MLI_IN_MINE.replace("{name}", &kept.name));
                        done.push(Done::Kept {
                            id: kept.id,
                            name: kept.name,
                            open: std::mem::take(&mut self.open_after),
                        });
                    }
                    Err(why) => {
                        self.panel = Panel::None;
                        self.problem = Some((MLI_IMPORT_FAILED, why));
                    }
                },
                Job::Export => match result_of(&result, model::parse_export) {
                    Ok(e) => self.panel = Panel::Exported(e),
                    Err(why) => {
                        self.panel = Panel::Export;
                        self.problem = Some((MLI_EXPORT_FAILED, why));
                    }
                },
                Job::Remove => match result_of(&result, model::parse_removed) {
                    Ok(_) => {
                        cx.shell.status = Some(MLI_REMOVED.to_owned());
                        done.push(Done::Removed);
                    }
                    Err(why) => self.problem = Some((MLI_REMOVE_FAILED, why)),
                },
            }
        }
        done
    }

    fn checked(&mut self, cx: &mut PageCx<'_>, result: &Result<Output, String>) {
        let file = file_name(&self.path_text);
        let parsed = match result {
            Ok(out) => model::parse_check(&out.stdout).map_err(|_| failure_of(out)),
            Err(why) => Err(why.clone()),
        };
        match parsed {
            Ok(Ok(list)) => {
                self.dup = Dup::None;
                let needs_ttw = list.needs_ttw();
                self.panel = Panel::Preview {
                    path: self.path_text.clone(),
                    list,
                    have: None,
                    needs_ttw,
                };
                if let Some(instance) = cx.shell.instance.clone() {
                    let profile = Some(cx.shell.active_profile.clone()).filter(|p| !p.is_empty());
                    if let Ok(job) = start(
                        cx,
                        &model::plan_command(&self.path_text, &instance, profile.as_deref()),
                    ) {
                        self.pending.add(Job::FilePlan, job);
                    }
                }
            }
            Ok(Err(refusal)) => self.panel = Panel::Refused { file, refusal },
            Err(why) => {
                self.panel = Panel::Refused {
                    file,
                    refusal: Refusal {
                        why: model::Why::Unreadable,
                        line: None,
                        message: why,
                        problems: Vec::new(),
                    },
                };
            }
        }
    }

    /// What the profile has of the file's list, and whether the list's Tale of Two Wastelands is in it.
    fn planned(&mut self, result: &Result<Output, String>, lists: &[Summary]) {
        let Panel::Preview {
            list,
            have,
            needs_ttw,
            ..
        } = &mut self.panel
        else {
            return;
        };
        let Ok(plan) = result_of(result, model::parse_plan) else {
            return;
        };
        let present = |id: &str| {
            plan.items
                .iter()
                .any(|p| p.id == id && p.stand == model::Stand::Present)
        };
        *have = Some(
            plan.items
                .iter()
                .filter(|p| p.stand == model::Stand::Present)
                .count(),
        );
        *needs_ttw = list.needs_ttw()
            && !list
                .mods
                .iter()
                .any(|m| m.from == Where::Tool && present(&m.id));
        self.dup = match duplicate(list, lists) {
            Some((true, _)) => Dup::Both,
            Some((false, _)) => Dup::Replace,
            None => Dup::None,
        };
    }

    /// Draws the open card.
    pub fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens, lists: &[Summary]) {
        if let Some((e, why)) = &self.problem {
            super::settings::error_block(ui, t, e, Some(why));
        }
        match self.panel.clone() {
            Panel::None => {}
            Panel::Pick => self.pick(ui, cx, t),
            Panel::Checking { file } => {
                blocks::working_card(ui, t, &MLI_CHECKING.replace("{file}", &file), Some(None));
                ui.label(RichText::new(MLI_CHECKING_NOTE).color(t.muted.color()));
            }
            Panel::Refused { file, refusal } => self.refused(ui, t, &file, &refusal),
            Panel::Preview {
                list,
                have,
                needs_ttw,
                ..
            } => self.preview(ui, cx, t, (&list, have, needs_ttw), lists),
            Panel::Keeping { name } => {
                blocks::working_card(ui, t, &MLI_KEEPING.replace("{name}", &name), Some(None));
            }
            Panel::Export => self.export_form(ui, cx, t),
            Panel::Exporting => blocks::working_card(ui, t, MLI_EXPORTING, Some(None)),
            Panel::Exported(e) => self.exported(ui, cx, t, &e, lists),
        }
    }

    fn pick(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        let mut check = None;
        let mut cancel = false;
        let over = cx
            .repaint
            .as_ref()
            .is_some_and(|c| c.input(|i| !i.raw.hovered_files.is_empty()));
        widgets::card(ui, |ui| {
            widgets::section_header(ui, MLI_IMPORT_TITLE);
            ui.label(RichText::new(MLI_IMPORT_BODY).color(t.muted.color()));
            let path_label = ui.label(RichText::new(MLI_PATH_HINT).color(t.muted.color()));
            ui.horizontal(|ui| {
                let browse_width = 160.0;
                let width = (ui.available_width() - browse_width).max(120.0);
                ui.add(
                    egui::TextEdit::singleline(&mut self.path_text)
                        .hint_text(MLI_PATH_HINT)
                        .desired_width(width),
                )
                .labelled_by(path_label.id);
                if ui
                    .add_enabled_ui(
                        cx.shell.picker.available() && !cx.shell.picker.is_open(),
                        |ui| {
                            widgets::button_icon(
                                ui,
                                ButtonKind::Ghost,
                                Some(Icon::Folder),
                                MLI_BROWSE,
                            )
                        },
                    )
                    .inner
                    .clicked()
                {
                    let start = cx.shell.home.as_ref().map(|h| h.join("Downloads"));
                    cx.shell.picker.ask(
                        IMPORT_TAG,
                        Ask::file(MLI_IMPORT_TITLE, &["toml", "txt"], start),
                        cx.repaint.clone(),
                    );
                }
            });
            drop_zone(ui, t, over);
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), widgets::sizes::BUTTON_HEIGHT),
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    let ready = !self.path_text.trim().is_empty();
                    if ui
                        .add_enabled_ui(ready, |ui| {
                            widgets::button(ui, ButtonKind::Primary, MLI_CHECK)
                        })
                        .inner
                        .clicked()
                    {
                        check = Some(self.path_text.trim().to_owned());
                    }
                    cancel = widgets::button(ui, ButtonKind::Quiet, MLI_CANCEL).clicked();
                },
            );
        });
        if let Some(path) = check {
            self.check(cx, &path);
        }
        if cancel {
            self.panel = Panel::None;
        }
    }

    fn refused(&mut self, ui: &mut egui::Ui, t: &Tokens, file: &str, r: &Refusal) {
        let title = r.title();
        let (again, close, copy) = blocks::notice_card(
            ui,
            t,
            Mark::Problem,
            &title,
            &format!("{file}: {}", r.detail()),
            |ui| {
                let again = widgets::button(ui, ButtonKind::Primary, MLI_PICK_ANOTHER).clicked();
                let close = widgets::button(ui, ButtonKind::Quiet, MLI_CLOSE).clicked();
                let copy = widgets::button_icon(ui, ButtonKind::Ghost, Some(Icon::Copy), MLI_COPY)
                    .clicked();
                (again, close, copy)
            },
        );
        if !r.problems.is_empty() {
            widgets::card(ui, |ui| {
                for p in &r.problems {
                    widgets::row_frame(ui, false, |ui| {
                        ui.add(egui::Label::new(p.as_str()).wrap());
                    });
                }
            });
        }
        if copy {
            let mut text = format!("{file}: {title}\n{}", r.detail());
            for p in &r.problems {
                text.push_str("\n  ");
                text.push_str(p);
            }
            ui.ctx().copy_text(text);
        }
        if again {
            self.panel = Panel::Pick;
        }
        if close {
            self.panel = Panel::None;
        }
    }

    #[allow(clippy::too_many_lines)] // one card: what is in the list, the notices and the choices
    fn preview(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        t: &Tokens,
        (list, have, needs_ttw): (&ListDoc, Option<usize>, bool),
        lists: &[Summary],
    ) {
        let (mut back, mut keep, mut install) = (false, false, false);
        let dup = duplicate(list, lists);
        let from = |w: Where| list.mods.iter().filter(|m| m.from == w).count();
        let places: Vec<String> = [
            (Where::Nexus, "Nexus"),
            (Where::Site, "Mod sites"),
            (Where::ByHand, "By hand"),
            (Where::Tool, "Built from your files"),
        ]
        .iter()
        .filter(|(w, _)| from(*w) > 0)
        .map(|(w, label)| format!("{} {label}", from(*w)))
        .collect();
        let profile = cx.shell.active_profile.clone();
        widgets::card(ui, |ui| {
            ui.label(
                RichText::new(&list.name)
                    .size(crate::theme::base(ui.ctx()) * 1.2)
                    .strong(),
            );
            if let Some(d) = &list.description {
                ui.label(RichText::new(d).color(t.muted.color()));
            }
            let groups = match list.groups.len() {
                0 => MLI_P_MODS_VALUE.replace("{n}", &list.mods.len().to_string()),
                1 => MLI_P_MODS_GROUP.replace("{n}", &list.mods.len().to_string()),
                g => MLI_P_MODS_GROUPS
                    .replace("{n}", &list.mods.len().to_string())
                    .replace("{g}", &g.to_string()),
            };
            let off = list.mods.iter().filter(|m| !m.enabled).count();
            let mut rows = vec![
                (MLI_P_MODS.to_owned(), groups),
                (
                    MLI_P_FROM.to_owned(),
                    if places.is_empty() {
                        MLI_P_NOTHING.to_owned()
                    } else {
                        places.join(" · ")
                    },
                ),
                (MLI_P_OFF.to_owned(), off.to_string()),
            ];
            if let Some(n) = have {
                rows.push((MLI_P_HAVE.replace("{profile}", &profile), n.to_string()));
            }
            egui::Grid::new("mod-list-preview")
                .num_columns(2)
                .min_col_width(crate::layout::DETAILS_LABEL_WIDTH)
                .spacing([0.0, widgets::sizes::ROWS_GAP])
                .show(ui, |ui| {
                    for (label, value) in rows {
                        ui.label(RichText::new(label).color(t.muted.color()));
                        ui.add(egui::Label::new(value).wrap());
                        ui.end_row();
                    }
                });
            ui.label(RichText::new(MLI_NOTHING_CHANGED).color(t.muted.color()));
        });
        if needs_ttw {
            blocks::notice_card(
                ui,
                t,
                Mark::Warning,
                MLI_NEEDS_TTW,
                MLI_NEEDS_TTW_BODY,
                |_| (),
            );
        }
        if let Some((bundled, name)) = &dup {
            let body = if *bundled {
                MLI_DUP_BUNDLED
            } else {
                MLI_DUP_OWN
            };
            let chosen = blocks::notice_card(
                ui,
                t,
                Mark::Info,
                &MLI_DUP_TITLE.replace("{name}", name),
                body,
                |ui| {
                    let labels: Vec<String> = if *bundled {
                        vec![MLI_BOTH.to_owned()]
                    } else {
                        vec![MLI_REPLACE.to_owned(), MLI_BOTH.to_owned()]
                    };
                    let at = usize::from(!*bundled && self.dup != Dup::Replace);
                    widgets::segmented(ui, &labels, at)
                },
            );
            if let Some(i) = chosen {
                self.dup = if *bundled || i == 1 {
                    Dup::Both
                } else {
                    Dup::Replace
                };
            }
        }
        widgets::card(ui, |ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), widgets::sizes::BUTTON_HEIGHT),
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    install = ui
                        .add_enabled_ui(!needs_ttw, |ui| {
                            widgets::button(ui, ButtonKind::Primary, MLI_INSTALL_NOW)
                        })
                        .inner
                        .clicked();
                    keep = widgets::button(ui, ButtonKind::Ghost, MLI_KEEP).clicked();
                    back = widgets::button(ui, ButtonKind::Quiet, MLI_BACK).clicked();
                },
            );
        });
        if back {
            self.panel = Panel::Pick;
        }
        if keep || install {
            self.keep(cx, install);
        }
    }

    #[allow(clippy::too_many_lines)] // one card: what goes in, the name, the target and where it goes
    fn export_form(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>, t: &Tokens) {
        let profile = cx.shell.active_profile.clone();
        let (mut go, mut cancel, mut choose) = (false, false, false);
        let file = std::path::Path::new(&self.dir_text)
            .join(format!("{}.toml", model::slug_of(&self.name_text)));
        widgets::card(ui, |ui| {
            widgets::section_header(ui, &MLI_EXPORT_TITLE.replace("{profile}", &profile));
            for (label, tags, tone, icon) in [
                (
                    MLI_GOES_IN,
                    [MLI_T_MODS_ORDER, MLI_T_ON, MLI_T_PLUGINS, MLI_T_NEXUS].as_slice(),
                    Tone::Neutral,
                    None,
                ),
                (
                    MLI_STAYS_OUT,
                    [MLI_T_MOD_FILES, MLI_T_GAME_FILES].as_slice(),
                    Tone::Ok,
                    Some(Icon::Lock),
                ),
            ] {
                widgets::row_frame(ui, false, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(label);
                        for tag in tags {
                            widgets::tag_icon(ui, tone, icon, tag);
                        }
                    });
                });
            }
            widgets::row_frame(ui, false, |ui| {
                ui.horizontal(|ui| {
                    let name_label = ui.label(MLI_NAME_LABEL);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.name_text)
                            .char_limit(60)
                            .desired_width(ui.available_width()),
                    )
                    .labelled_by(name_label.id);
                });
            });
            widgets::row_frame(ui, false, |ui| {
                ui.horizontal(|ui| {
                    ui.label(MLI_MADE_FOR);
                    let labels = vec![MLI_NEW_VEGAS.to_owned(), MLI_WITH_TTW.to_owned()];
                    let at = usize::from(self.made == Made::Ttw);
                    if let Some(i) = widgets::segmented(ui, &labels, at) {
                        self.made = if i == 1 { Made::Ttw } else { Made::Vanilla };
                    }
                });
            });
            widgets::row_frame(ui, false, |ui| {
                ui.horizontal(|ui| {
                    let save_label = ui.label(MLI_SAVE_TO);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        choose = ui
                            .add_enabled_ui(
                                cx.shell.picker.available() && !cx.shell.picker.is_open(),
                                |ui| {
                                    widgets::small_button_icon(
                                        ui,
                                        ButtonKind::Ghost,
                                        Some(Icon::Folder),
                                        MLI_CHOOSE,
                                    )
                                },
                            )
                            .inner
                            .clicked();
                        if cx.shell.picker.available() {
                            let shown = if self.dir_text.is_empty() {
                                MLI_NO_FOLDER.to_owned()
                            } else {
                                file.to_string_lossy().into_owned()
                            };
                            ui.add(
                                egui::Label::new(
                                    RichText::new(shown).monospace().color(t.muted.color()),
                                )
                                .truncate(),
                            );
                        } else {
                            // No dialog can open here: the folder is typed.
                            ui.add(
                                egui::TextEdit::singleline(&mut self.dir_text)
                                    .hint_text(MLI_FOLDER_HINT)
                                    .desired_width(ui.available_width()),
                            )
                            .labelled_by(save_label.id);
                        }
                    });
                });
            });
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), widgets::sizes::BUTTON_HEIGHT),
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    let ready = !self.name_text.trim().is_empty() && !self.dir_text.is_empty();
                    go = ui
                        .add_enabled_ui(ready, |ui| {
                            widgets::button_icon(
                                ui,
                                ButtonKind::Primary,
                                Some(Icon::Up),
                                MLI_EXPORT,
                            )
                        })
                        .inner
                        .clicked();
                    cancel = widgets::button(ui, ButtonKind::Quiet, MLI_CANCEL).clicked();
                },
            );
        });
        if choose {
            let start =
                (!self.dir_text.is_empty()).then(|| std::path::PathBuf::from(&self.dir_text));
            cx.shell.picker.ask(
                EXPORT_TAG,
                Ask::folder(MLI_SAVE_TO, start),
                cx.repaint.clone(),
            );
        }
        if go {
            self.export(cx);
        }
        if cancel {
            self.panel = Panel::None;
        }
    }

    fn exported(
        &mut self,
        ui: &mut egui::Ui,
        cx: &mut PageCx<'_>,
        t: &Tokens,
        e: &Exported,
        lists: &[Summary],
    ) {
        let mut body = if e.mods == 1 {
            MLI_SAVED_ONE.to_owned()
        } else {
            MLI_SAVED_BODY.replace("{n}", &e.mods.to_string())
        };
        match e.by_hand {
            0 => {}
            1 => body = format!("{body} {MLI_BY_HAND_ONE}"),
            n => body = format!("{body} {}", MLI_BY_HAND.replace("{n}", &n.to_string())),
        }
        let (mine, done) = blocks::notice_card(ui, t, Mark::Ok, &file_name(&e.path), &body, |ui| {
            let done = widgets::button(ui, ButtonKind::Primary, MLI_DONE).clicked();
            let mine = widgets::button(ui, ButtonKind::Ghost, MLI_ADD_TO_MINE).clicked();
            (mine, done)
        });
        if mine && let Some(instance) = cx.shell.instance.clone() {
            let clash = lists.iter().any(|l| l.name.eq_ignore_ascii_case(&e.name));
            let dup = if clash { Dup::Both } else { Dup::None };
            self.begin_keep(cx, &e.path, &instance, &e.name, dup);
        }
        if done {
            self.panel = Panel::None;
        }
    }
}

/// The list in the Toolbox that a new list would share an id or a name with: whether it comes with raul, and its name.
fn duplicate(list: &ListDoc, lists: &[Summary]) -> Option<(bool, String)> {
    lists
        .iter()
        .find(|l| l.id == list.id || l.name.eq_ignore_ascii_case(&list.name))
        .map(|l| (l.path.is_none(), l.name.clone()))
}

fn file_name(path: &str) -> String {
    std::path::Path::new(path)
        .file_name()
        .map_or_else(|| path.to_owned(), |n| n.to_string_lossy().into_owned())
}

fn result_of<T>(
    result: &Result<Output, String>,
    parse: impl Fn(&str) -> Result<T, String>,
) -> Result<T, String> {
    let out = result.as_ref().map_err(Clone::clone)?;
    parse(&out.stdout).map_err(|why| {
        if out.code == Some(0) {
            why
        } else {
            failure_of(out)
        }
    })
}

/// The dashed box that says where a file can be dropped.
fn drop_zone(ui: &mut egui::Ui, t: &Tokens, over: bool) {
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 56.0), egui::Sense::hover());
    let colour = if over { t.accent } else { t.line };
    widgets::dashed_outline(
        ui,
        rect,
        f32::from(crate::layout::ROW_RADIUS),
        colour.color(),
    );
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        MLI_DROP,
        egui::FontId::proportional(crate::theme::base(ui.ctx())),
        t.muted.color(),
    );
}
