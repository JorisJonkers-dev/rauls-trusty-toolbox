// SPDX-License-Identifier: GPL-3.0-only
//! From the wizard's state to what one frame draws: pure functions of the state, tested without drawing.

use super::view::{
    Body, BuildButton, CardView, CountRow, DoneRow, EngineView, FindView, GameView, InstallButton,
    InstallRow, LodRow, LodStepView, ModsView, NavView, NoticeKind, NoticeView, PathView,
    ProfileView, ProgressView, QualityView, Snapshot, StorageView, TtwNeed, TtwView,
};
use super::{
    BAN_FALLOUT3_FOUND, BAN_GAME_FOUND, BAN_TTW_ADDED_VERSION, BAN_TTW_SPACE_BODY,
    BAN_TTW_SPACE_TITLE, BUILD_WAITING, DONE_NOT_BUILT, ENGINE_SUB, ENGINE_SUB_FAILED,
    ESTIMATE_NONE, FIND_BUSY, FIND_FAIL_FALLOUT3, FIND_FAIL_FALLOUT3_REQUIRED, FIND_FAIL_FILE,
    FIND_FAIL_FILE_REQUIRED, FIND_FAIL_GAME, FIND_FAIL_WRONG, FIND_FILE_FOUND, FIND_PLACES_FILE,
    FIND_PLACES_FO3, FIND_PLACES_GAME, FIND_WAITING, INFO_FAILED, INITIALISING,
    LABEL_FALLOUT3_FIND, LABEL_GAME_FIND, LABEL_PACKAGE_FIND, LABEL_STORAGE_FIND, LIST_FAILED,
    LOD_FAILED, LOD_LATER_SUB, LOD_WAITS_BODY, LOD_WAITS_UNREAD, MODS_INSTALL_NONE_YET,
    MODS_INSTALLING, MODS_INSTALLING_HOVER, MODS_LIST_UNREAD, MODS_NEXT_HOLD, MODS_TTW_FIRST,
    MODS_UNREAD_WAIT, NO_FILE, NO_FOLDER, NOTE_REQUIRED, PROFILE_ADD_TTW_LATER,
    PROFILE_BEAUTIFUL_ABOUT, PROFILE_EMPTY_ABOUT, PROFILE_EMPTY_FACTS, PROFILE_KEEP_ABOUT,
    PROFILE_NEEDS_TTW, PROFILE_READING, PROFILE_TOO_LONG, QUALITY_CUSTOM, QUALITY_READ_FAILED,
    QUALITY_UNKNOWN, ROW_DONE_GAME, ROW_DONE_LOD, ROW_DONE_PROFILE, ROW_DONE_STORAGE, ROW_DONE_TTW,
    ROW_ENGINE, ROW_MODS_DOWNLOAD, ROW_MODS_HELD, ROW_MODS_PRESENT, ROW_MODS_READY,
    SET_UP_ENGINE_WAITING, SPACE_READING_WHY, ST_ADDED, ST_BUILT, ST_ENGINE_FAILED, ST_ENGINE_NOT,
    ST_ENGINE_READY, ST_ENGINE_WORKING, ST_FOUND, ST_FREE, ST_FREE_UNKNOWN, ST_LOOKING,
    ST_NOT_ADDED, ST_NOT_BUILT, ST_NOT_FOUND, ST_READING, ST_SAVING, ST_WRONG, STORAGE_HINT, Setup,
    TTW_FAILED, TTW_HOLD, TTW_ROW_SUB, TTW_SKIPPED, TTW_TITLE, estimate_words, rail_name,
    refusal_of,
};
use crate::pages::PageCx;
use crate::pages::folders::FolderView;
use crate::pages::shared::{WAITING, available};
use crate::ui::folder::State as FolderState;
use crate::ui::lod_hero::LodState;
use crate::ui::picture::Quality;
use crate::ui::status::Kind as StatusKind;
use raul_ui_model::dialog::{NAME_MAX, NameError, Named};
use raul_ui_model::pages::lod::generate_command;
use raul_ui_model::pages::lod_quality::{PRESETS, Preset};
use raul_ui_model::pages::mod_lists::{Row, Where};
use raul_ui_model::pages::settings::{Fetch, Field, Key, Save};
use raul_ui_model::pages::setup::{
    Choice, Far, GB, GameInfo, InstanceStep, Missing, NEEDED_GB, PackageSearch, Starting, Step,
    TtwRun, detect_command,
};
use raul_ui_model::pages::ttw::DEFAULT_NEEDED_BYTES;

/// The search that runs for `seconds` has got this far, as a share: it slows down and never reaches the end, because
/// the job does not say how far it is.
fn guessed(seconds: f64) -> f32 {
    #[allow(clippy::cast_possible_truncation)]
    let p = (1.0 - (-seconds / 4.0).exp()) as f32;
    p.clamp(0.02, 0.95)
}

impl Setup {
    /// What this frame draws.
    pub(super) fn snapshot(&self, cx: &PageCx<'_>, now: f64) -> Snapshot {
        let state = &self.state;
        let steps: Vec<Step> = super::bar_steps(state);
        let cur = steps.iter().position(|s| *s == state.step).unwrap_or(0);
        let body = match &state.config {
            Fetch::Idle | Fetch::Loading => Body::Reading,
            Fetch::Failed(why) => Body::Unreadable(why.clone()),
            Fetch::Ready(_) => match state.step {
                Step::Welcome => Body::Welcome,
                Step::Game => Body::Game(self.game_view(now)),
                Step::Storage => Body::Storage(self.storage_view()),
                Step::Engine => Body::Engine(self.engine_view(cx)),
                Step::Ttw => Body::Ttw(self.ttw_view(now)),
                Step::Profile => Body::Profile(self.profile_view()),
                Step::Mods => Body::Mods(Box::new(self.mods_view(cx))),
                Step::Lod => Body::Lod(self.lod_view()),
                Step::Done => Body::Done(self.done_rows(cx)),
            },
        };
        let nav = match (&body, state.step) {
            (Body::Welcome | Body::Reading | Body::Unreadable(_), _) => None,
            _ => Some(self.nav_view()),
        };
        Snapshot {
            key: format!("wiz{}", state.step.number()),
            steps: steps.iter().map(|s| rail_name(*s).to_owned()).collect(),
            cur,
            welcome: !matches!(state.config, Fetch::Ready(_)) || state.step == Step::Welcome,
            body,
            nav,
            dialog: self.remove_key.then(super::remove_key_dialog),
        }
    }

    /// Whether Next was pressed too early and the step still lacks something: what is missing says Required.
    pub(super) fn required(&self) -> bool {
        self.extras.pressed == Some(self.state.step) && self.state.missing().is_some()
    }

    /// Back and Next under the step.
    pub(super) fn nav_view(&self) -> NavView {
        let s = &self.state;
        let missing = s.missing();
        let hold_reason = match (s.step, missing) {
            (Step::Ttw, Some(Missing::TtwInstalling)) => Some(TTW_HOLD),
            (Step::Lod, Some(Missing::Building)) => Some(super::LOD_HOLD),
            (Step::Mods, Some(Missing::ModsInstalling)) => Some(MODS_INSTALLING_HOVER),
            (Step::Mods, Some(Missing::ModsLeft)) => {
                Some(if matches!(s.list_plan, Fetch::Failed(_)) {
                    MODS_UNREAD_WAIT
                } else {
                    MODS_NEXT_HOLD
                })
            }
            _ => None,
        };
        let label = match s.step {
            Step::Done => Some(super::FINISH.to_owned()),
            _ => None,
        };
        let skip = match s.step {
            Step::Ttw => s.ttw != Choice::Chosen && !matches!(s.ttw_run, TtwRun::Installing(..)),
            Step::Mods => true,
            Step::Lod => {
                !s.mods_waiting() && !matches!(s.far, Far::Built | Far::Later | Far::Building)
            }
            _ => false,
        };
        NavView {
            ready: missing.is_none() && s.finding.is_none(),
            busy: s.advancing || s.adding,
            hold: hold_reason.map(|why| (true, why.to_owned())),
            skip,
            label,
        }
    }

    /// A folder of a step: the field of its key, as the step words it.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn folder(
        &self,
        id: &'static str,
        key: Key,
        label: &str,
        (state, why): (FolderState, Option<String>),
        none: &str,
        find: bool,
    ) -> FolderView {
        let path = self
            .state
            .field(key)
            .map_or_else(String::new, |f| f.draft.clone());
        // The games are found by the detection; the package has its own search.
        let find_off = (find && key != Key::TtwPackage)
            .then(|| {
                if !available(&detect_command()) {
                    Some(FIND_WAITING.to_owned())
                } else if self.state.finding.is_some_and(|looking| looking != key) {
                    Some(FIND_BUSY.to_owned())
                } else {
                    None
                }
            })
            .flatten();
        FolderView {
            id,
            key: Some(key),
            label: label.to_owned(),
            path,
            state,
            why,
            none: none.to_owned(),
            space: None,
            find,
            find_off,
            fixed: false,
        }
    }

    /// What the search for `key` says now: how far it is, while it runs.
    fn looking(&self, key: Key, now: f64) -> Option<f32> {
        self.extras
            .looks
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, at)| guessed(now - at))
    }

    /// The Game step.
    fn game_view(&self, now: f64) -> GameView {
        let s = &self.state;
        let refused = matches!(s.game.save, Save::Refused(_) | Save::Failed(_));
        let looking = s.finding == Some(Key::NewVegas);
        let nothing = s.found == Some(None) && s.game.saved.is_none();
        let ok = s.game.saved.is_some() && !s.game.changed() && !refused;
        let info = ok
            .then(|| s.game_info.as_ref().map(GameInfo::line))
            .flatten()
            .or_else(|| (ok && self.extras.info_error).then(|| INFO_FAILED.to_owned()));
        let pressed = self.required();
        let looks = if looking {
            (FolderState::Run, Some(ST_LOOKING.to_owned()))
        } else if self.being_saved(Key::NewVegas) {
            (FolderState::Run, Some(ST_SAVING.to_owned()))
        } else if ok {
            (FolderState::Ok, info)
        } else if refused {
            (
                FolderState::Err,
                Some(refusal_of(&s.game).unwrap_or_else(|| ST_WRONG.to_owned())),
            )
        } else if pressed {
            (FolderState::Err, Some(NOTE_REQUIRED.to_owned()))
        } else if nothing {
            (FolderState::Err, Some(ST_NOT_FOUND.to_owned()))
        } else {
            (FolderState::Off, None)
        };
        let folder = self.folder(
            "wgame",
            Key::NewVegas,
            LABEL_GAME_FIND,
            looks,
            NO_FOLDER,
            true,
        );
        let wrong_path = !s.game.draft.trim().is_empty();
        let searched = looking || ok || refused || nothing || s.find_failed.is_some();
        let fail = match &s.find_failed {
            Some(why) if why == WAITING.what => FIND_WAITING.to_owned(),
            Some(why) => why.clone(),
            None if !available(&detect_command()) => FIND_WAITING.to_owned(),
            None if wrong_path => FIND_FAIL_WRONG.to_owned(),
            None => FIND_FAIL_GAME.to_owned(),
        };
        let find = searched.then(|| FindView {
            p: looking.then(|| self.looking(Key::NewVegas, now).unwrap_or(0.02)),
            places: FIND_PLACES_GAME.iter().map(|p| (*p).to_owned()).collect(),
            ok: ok.then(|| BAN_GAME_FOUND.replace("{where}", &where_of(&s.game.draft))),
            fail,
        });
        GameView {
            path: PathView {
                folder,
                find,
                divided: false,
            },
        }
    }

    /// The Storage step.
    fn storage_view(&self) -> StorageView {
        let s = &self.state;
        let free = s.free_gb();
        let low = s.low_space();
        let refused = matches!(s.storage.save, Save::Refused(_) | Save::Failed(_));
        let saved = s.storage.saved.is_some() && !s.storage.changed() && !refused;
        let looks = if self.being_saved(Key::StorageRoot) {
            (FolderState::Run, Some(ST_SAVING.to_owned()))
        } else if refused {
            (
                FolderState::Err,
                Some(refusal_of(&s.storage).unwrap_or_default()),
            )
        } else if saved {
            match (&s.space, free) {
                (Fetch::Loading, _) => (FolderState::Ok, Some(SPACE_READING_WHY.to_owned())),
                (_, Some(_)) if low => (FolderState::Warn, None),
                (_, Some(_)) => (FolderState::Ok, None),
                _ => (FolderState::Ok, Some(ST_FREE_UNKNOWN.to_owned())),
            }
        } else if self.required() {
            (FolderState::Err, Some(NOTE_REQUIRED.to_owned()))
        } else {
            (FolderState::Off, Some(STORAGE_HINT.to_owned()))
        };
        let mut folder = self.folder(
            "wstore",
            Key::StorageRoot,
            LABEL_STORAGE_FIND,
            looks,
            NO_FOLDER,
            false,
        );
        if saved && let Some(free) = free {
            #[allow(clippy::cast_precision_loss)]
            let free = free as f32;
            #[allow(clippy::cast_precision_loss)]
            let need = NEEDED_GB as f32;
            folder.space = Some((free, need));
        }
        StorageView { folder, low }
    }

    /// The Engine step.
    fn engine_view(&self, cx: &PageCx<'_>) -> EngineView {
        let name = cx
            .shell
            .engine_version
            .as_ref()
            .map_or_else(|| ROW_ENGINE.to_owned(), |v| format!("{ROW_ENGINE} {v}"));
        let pressed = self.required();
        let step = &self.state.instance_step;
        let status = match step {
            InstanceStep::Idle if pressed => (StatusKind::Fail, NOTE_REQUIRED.to_owned()),
            InstanceStep::Idle => (StatusKind::Wait, ST_ENGINE_NOT.to_owned()),
            InstanceStep::Initialising | InstanceStep::Targeting => {
                (StatusKind::Run, ST_ENGINE_WORKING.to_owned())
            }
            InstanceStep::Made => (StatusKind::Ok, ST_ENGINE_READY.to_owned()),
            InstanceStep::Failed(_) => (StatusKind::Fail, ST_ENGINE_FAILED.to_owned()),
        };
        let (target, init) = self.engine_commands();
        let has = std::path::Path::new(&self.state.instance().unwrap_or_default()).exists();
        let can = available(&target) && (has || available(&init));
        let failed = matches!(step, InstanceStep::Failed(_));
        let retry = match step {
            InstanceStep::Failed(_) => Some(true),
            InstanceStep::Idle if can => Some(false),
            _ => None,
        };
        EngineView {
            name,
            sub: if failed {
                ENGINE_SUB_FAILED
            } else {
                ENGINE_SUB
            }
            .to_owned(),
            status,
            working: matches!(step, InstanceStep::Initialising | InstanceStep::Targeting),
            doing: match step {
                InstanceStep::Initialising => Some(INITIALISING.to_owned()),
                InstanceStep::Targeting => Some(super::TARGETING.to_owned()),
                _ => None,
            },
            retry: retry.map(|failed| (failed, pressed)),
            failed: match step {
                InstanceStep::Failed(why) => Some(why.clone()),
                _ => None,
            },
            unavailable: (*step == InstanceStep::Idle && !can)
                .then(|| SET_UP_ENGINE_WAITING.to_owned()),
        }
    }

    /// The TTW step.
    #[allow(clippy::too_many_lines)]
    fn ttw_view(&self, now: f64) -> TtwView {
        let s = &self.state;
        let pressed = self.required();
        let installing = matches!(s.ttw_run, TtwRun::Installing(..));
        let locked = s.ttw != Choice::Undecided || installing;
        // The Fallout 3 folder.
        let looking = s.finding == Some(Key::Fallout3);
        let have = !s.fallout3.draft.trim().is_empty() || s.fallout3.saved.is_some();
        let refused = matches!(s.fallout3.save, Save::Refused(_) | Save::Failed(_));
        let looks = if looking {
            (FolderState::Run, Some(ST_LOOKING.to_owned()))
        } else if self.being_saved(Key::Fallout3) {
            (FolderState::Run, Some(ST_SAVING.to_owned()))
        } else if refused {
            (
                FolderState::Err,
                Some(refusal_of(&s.fallout3).unwrap_or_default()),
            )
        } else if have {
            (FolderState::Ok, None)
        } else if s.found == Some(None) || pressed {
            (FolderState::Err, None)
        } else {
            (FolderState::Off, None)
        };
        let fo3 = self.folder(
            "wfo3",
            Key::Fallout3,
            LABEL_FALLOUT3_FIND,
            looks,
            NO_FOLDER,
            !locked,
        );
        let fo3_searched = looking || have || refused || s.found == Some(None) || pressed;
        let fo3_find = fo3_searched.then(|| FindView {
            p: looking.then(|| self.looking(Key::Fallout3, now).unwrap_or(0.02)),
            places: FIND_PLACES_FO3.iter().map(|p| (*p).to_owned()).collect(),
            ok: (have && !refused).then(|| BAN_FALLOUT3_FOUND.to_owned()),
            fail: if pressed {
                FIND_FAIL_FALLOUT3_REQUIRED
            } else {
                FIND_FAIL_FALLOUT3
            }
            .to_owned(),
        });
        // The installer file.
        let searching = s.package_search == PackageSearch::Looking;
        let have_file = !s.ttw_package.draft.trim().is_empty() || s.ttw_package.saved.is_some();
        let refused_file = matches!(s.ttw_package.save, Save::Refused(_) | Save::Failed(_));
        let looks = if searching {
            (FolderState::Run, Some(ST_LOOKING.to_owned()))
        } else if self.being_saved(Key::TtwPackage) {
            (FolderState::Run, Some(ST_SAVING.to_owned()))
        } else if refused_file {
            (
                FolderState::Err,
                Some(refusal_of(&s.ttw_package).unwrap_or_default()),
            )
        } else if have_file {
            (FolderState::Ok, None)
        } else if s.package_search == PackageSearch::NotFound || pressed {
            (FolderState::Err, None)
        } else {
            (FolderState::Off, None)
        };
        let mut file = self.folder(
            "wfile",
            Key::TtwPackage,
            LABEL_PACKAGE_FIND,
            looks,
            NO_FILE,
            !locked,
        );
        file.fixed = false;
        let file_searched = searching
            || have_file
            || refused_file
            || s.package_search == PackageSearch::NotFound
            || pressed;
        let file_find = file_searched.then(|| FindView {
            p: searching.then(|| self.looking(Key::TtwPackage, now).unwrap_or(0.02)),
            places: FIND_PLACES_FILE.iter().map(|p| (*p).to_owned()).collect(),
            ok: (have_file && !refused_file).then(|| FIND_FILE_FOUND.to_owned()),
            fail: if pressed {
                FIND_FAIL_FILE_REQUIRED
            } else {
                FIND_FAIL_FILE
            }
            .to_owned(),
        });
        // The TTW row and its bar.
        let version = self
            .extras
            .ttw_version
            .as_ref()
            .map(|v| BAN_TTW_ADDED_VERSION.replace("{v}", v));
        let status = match (&s.ttw, &s.ttw_run) {
            (_, TtwRun::Installing(..)) => (StatusKind::Run, super::ST_TTW_INSTALLING.to_owned()),
            (Choice::Chosen, _) => (StatusKind::Ok, ST_ADDED.to_owned()),
            (Choice::Skipped, _) => (StatusKind::Wait, TTW_SKIPPED.to_owned()),
            (Choice::Undecided, TtwRun::Failed(_)) => {
                (StatusKind::Fail, super::ST_TTW_FAILED.to_owned())
            }
            (Choice::Undecided, TtwRun::Idle) => (StatusKind::Wait, ST_NOT_ADDED.to_owned()),
        };
        let settled =
            |f: &Field| !f.changed() && !matches!(f.save, Save::Refused(_) | Save::Failed(_));
        let present = |f: &Field| !f.draft.trim().is_empty();
        let ready = present(&s.fallout3)
            && present(&s.ttw_package)
            && self.ttw_room()
            && !s.adding
            && !s.saving()
            && settled(&s.fallout3)
            && settled(&s.ttw_package);
        let failed = matches!(s.ttw_run, TtwRun::Failed(_));
        let install = match (&s.ttw, &s.ttw_run) {
            (_, TtwRun::Installing(..)) | (Choice::Chosen, _) => None,
            _ => Some(InstallButton {
                label: if failed {
                    super::TTW_TRY_AGAIN
                } else {
                    super::TTW_ADD
                }
                .to_owned(),
                disabled: !ready && !pressed,
                nudge: pressed && ready,
                retry: failed,
            }),
        };
        let progress = match &s.ttw_run {
            TtwRun::Installing(percent, phase) => Some(ProgressView {
                pct: percent.map_or(0.0, f32::from),
                stage: None,
                done: false,
                indeterminate: percent.is_none(),
                doing: Some(if phase.is_empty() {
                    ST_ENGINE_WORKING.to_owned()
                } else {
                    phase.clone()
                }),
                err: false,
            }),
            _ => None,
        };
        let mut notices = Vec::new();
        if let TtwRun::Failed(why) = &s.ttw_run {
            notices.push(NoticeView {
                kind: NoticeKind::Err,
                text: TTW_FAILED.what.to_owned(),
                details: Some(format!("{}\n{why}", TTW_FAILED.detail)),
            });
        }
        if s.ttw == Choice::Undecided && !self.ttw_room() {
            let free = s.free_gb().unwrap_or(0);
            notices.push(NoticeView {
                kind: NoticeKind::Err,
                text: BAN_TTW_SPACE_TITLE.to_owned(),
                details: Some(
                    BAN_TTW_SPACE_BODY
                        .replace("{need}", &(DEFAULT_NEEDED_BYTES / GB).to_string())
                        .replace("{free}", &free.to_string()),
                ),
            });
        }
        TtwView {
            fo3: PathView {
                folder: fo3,
                find: fo3_find,
                divided: false,
            },
            file: PathView {
                folder: file,
                find: file_find,
                divided: true,
            },
            name: version.unwrap_or_else(|| TTW_TITLE.to_owned()),
            sub: TTW_ROW_SUB.to_owned(),
            status,
            install,
            cancel: installing,
            progress,
            notices,
        }
    }

    /// The Profile step.
    fn profile_view(&self) -> ProfileView {
        let s = &self.state;
        let ttw_added = s.ttw == Choice::Chosen;
        let mut offered = Vec::new();
        if s.profile_has_mods() {
            offered.push(Starting::Keep);
        }
        offered.extend(Starting::ALL);
        let cards = offered
            .iter()
            .map(|starting| {
                let (text, facts) = match starting {
                    Starting::Keep => (PROFILE_KEEP_ABOUT.to_owned(), self.keep_facts()),
                    Starting::Beautiful => (
                        PROFILE_BEAUTIFUL_ABOUT.to_owned(),
                        self.beautiful_facts(ttw_added),
                    ),
                    Starting::Empty => (
                        PROFILE_EMPTY_ABOUT.to_owned(),
                        vec![(PROFILE_EMPTY_FACTS.to_owned(), false)],
                    ),
                };
                CardView {
                    starting: *starting,
                    title: starting.card().to_owned(),
                    text,
                    facts,
                }
            })
            .collect();
        let mut notices = Vec::new();
        match s.profile_name() {
            Err(NameError::Duplicate) => {
                if let Some(text) = NameError::Duplicate.text(Named::Profile) {
                    notices.push(NoticeView {
                        kind: NoticeKind::Err,
                        text: text.to_owned(),
                        details: None,
                    });
                }
            }
            Err(NameError::TooLong) => notices.push(NoticeView {
                kind: NoticeKind::Err,
                text: PROFILE_TOO_LONG.replace("{n}", &NAME_MAX.to_string()),
                details: None,
            }),
            Err(_) | Ok(_) => {}
        }
        if let Fetch::Failed(why) = &s.list_install {
            notices.push(NoticeView {
                kind: NoticeKind::Err,
                text: LIST_FAILED.what.to_owned(),
                details: Some(format!("{}\n{why}", LIST_FAILED.detail)),
            });
        }
        ProfileView {
            cards,
            chosen: s.starting,
            locked: s.list_install == Fetch::Loading,
            notices,
        }
    }

    /// The Instance's profile with its name and Mods, for the cards that speak of it.
    fn existing_line(&self) -> (String, usize) {
        self.state.existing.ready().map_or_else(
            || (self.state.profile.clone(), 0),
            |e| (e.profile.clone(), e.mods),
        )
    }

    /// What the Keep card says it holds.
    fn keep_facts(&self) -> Vec<(String, bool)> {
        let (name, mods) = self.existing_line();
        vec![(format!("{name} \u{b7} {mods} mods on"), false)]
    }

    /// What the Beautiful card says it holds, from what `raul modlist install --dry-run` read.
    fn beautiful_facts(&self, ttw_added: bool) -> Vec<(String, bool)> {
        let mut facts = Vec::new();
        match &self.state.list_plan {
            Fetch::Ready(p) => {
                facts.push((format!("{} mods", p.total()), false));
                if p.installable > 0 {
                    facts.push((format!("{} ready in your downloads", p.installable), false));
                }
                if p.to_download > 0 {
                    facts.push((format!("{} to download", p.to_download), false));
                }
            }
            Fetch::Failed(why) => facts.push((why.clone(), false)),
            Fetch::Idle | Fetch::Loading => facts.push((PROFILE_READING.to_owned(), false)),
        }
        let mut needs = PROFILE_NEEDS_TTW.to_owned();
        if !ttw_added {
            needs.push_str(", ");
            needs.push_str(PROFILE_ADD_TTW_LATER);
        }
        facts.push((needs, !ttw_added));
        facts
    }

    /// The Mods step.
    #[allow(clippy::too_many_lines)]
    fn mods_view(&self, cx: &PageCx<'_>) -> ModsView {
        let s = &self.state;
        let plan = self.mods_plan().cloned();
        let busy = s.list_install == Fetch::Loading;
        let rows = self.list.rows();
        // A list with TTW in it waits for TTW, which this setup installs on its own step.
        let needs_ttw = !s.want_ttw()
            && rows.as_ref().is_some_and(|(_, rows)| {
                rows.iter()
                    .any(|r| r.item.from == Where::Tool && r.row != Row::Present)
            });
        let ready = match &s.list_install {
            Fetch::Ready(_) => 0,
            _ => plan.as_ref().map_or(0, |p| p.installable),
        };
        let stopping = self.list_stopping.is_some();
        let why = if busy || stopping {
            Some(MODS_INSTALLING_HOVER.to_owned())
        } else if needs_ttw {
            Some(MODS_TTW_FIRST.to_owned())
        } else if ready == 0 {
            Some(MODS_INSTALL_NONE_YET.to_owned())
        } else {
            None
        };
        let counts = plan.as_ref().map_or_else(Vec::new, |p| {
            vec![
                CountRow {
                    name: ROW_MODS_PRESENT.to_owned(),
                    sub: super::SUB_MODS_PRESENT.to_owned(),
                    lead: StatusKind::Ok,
                    count: p.present,
                    status: None,
                },
                CountRow {
                    name: ROW_MODS_READY.to_owned(),
                    sub: super::SUB_MODS_READY.to_owned(),
                    lead: StatusKind::Ready,
                    count: ready,
                    status: None,
                },
                CountRow {
                    name: ROW_MODS_DOWNLOAD.to_owned(),
                    sub: super::SUB_MODS_DOWNLOAD.to_owned(),
                    lead: StatusKind::Dl,
                    count: p.to_download,
                    status: Some(if p.to_download == 0 {
                        (StatusKind::Ok, super::ST_NONE.to_owned())
                    } else {
                        (StatusKind::Wait, super::ST_NOT_YET.to_owned())
                    }),
                },
                CountRow {
                    name: ROW_MODS_HELD.to_owned(),
                    sub: super::SUB_MODS_HELD.to_owned(),
                    lead: StatusKind::Warn,
                    count: p.held,
                    status: None,
                },
            ]
        });
        let progress = busy
            .then(|| {
                self.list_job
                    .and_then(|id| cx.jobs.table().get(id))
                    .map(|job| {
                        let last = job.log_tail.last().cloned().unwrap_or_default();
                        let doing = format!("{} \u{b7} {last}", job.progress_text());
                        #[allow(clippy::cast_precision_loss)]
                        let fraction = job
                            .total
                            .map(|of| (job.done as f32 / of.max(1) as f32).min(1.0));
                        ProgressView {
                            pct: fraction.map_or(0.0, |f| (f * 100.0).round()),
                            stage: None,
                            done: false,
                            indeterminate: fraction.is_none(),
                            doing: Some(doing),
                            err: false,
                        }
                    })
            })
            .flatten();
        let mut notices = Vec::new();
        for failed in [&s.list_plan, &s.list_install] {
            if let Fetch::Failed(why) = failed {
                notices.push(NoticeView {
                    kind: NoticeKind::Err,
                    text: LIST_FAILED.what.to_owned(),
                    details: Some(format!("{}\n{why}", LIST_FAILED.detail)),
                });
            }
        }
        if busy {
            notices.push(NoticeView {
                kind: NoticeKind::Info,
                text: MODS_INSTALLING.to_owned(),
                details: None,
            });
        }
        let reading = plan.is_none() && matches!(s.list_plan, Fetch::Idle | Fetch::Loading);
        ModsView {
            nexus: crate::pages::parts::nexus_row::view_of(&self.nexus, self.nexus_replacing),
            ttw: needs_ttw.then(|| TtwNeed {
                list: s.starting.card().to_owned(),
                required: self.required(),
            }),
            counts,
            install: InstallRow {
                sub: super::SUB_MODS_INSTALL.to_owned(),
                ready,
                busy: busy || stopping,
                cancel: busy,
                why,
            },
            progress,
            notices,
            reading,
            list: rows,
            list_unread: self
                .list
                .failed
                .as_ref()
                .map(|why| MODS_LIST_UNREAD.replace("{why}", why)),
        }
    }

    /// The LOD step.
    #[allow(clippy::too_many_lines)]
    fn lod_view(&self) -> LodStepView {
        let s = &self.state;
        let waits = s.mods_waiting().then(|| {
            s.mods_left().map_or(LOD_WAITS_UNREAD.to_owned(), |left| {
                LOD_WAITS_BODY.replace("{n}", &left.to_string())
            })
        });
        let building = s.far == Far::Building;
        let state = match s.far {
            Far::Building => LodState::Building,
            Far::Built => LodState::Ok,
            _ => LodState::Never,
        };
        let estimate = self
            .extras
            .estimate
            .as_ref()
            .map_or_else(|| ESTIMATE_NONE.to_owned(), estimate_words);
        let known = self.extras.preset != super::Quality::Unknown;
        let chosen = match self.extras.preset {
            super::Quality::Is(p) => Some(p),
            _ => None,
        };
        let blurb = match self.extras.preset {
            super::Quality::Unknown if self.extras.quality_error => QUALITY_READ_FAILED,
            super::Quality::Unknown => QUALITY_UNKNOWN,
            super::Quality::Custom => QUALITY_CUSTOM,
            super::Quality::Is(Preset::Performance) => crate::pages::lod::QUALITY_PERFORMANCE,
            super::Quality::Is(Preset::Balanced) => crate::pages::lod::QUALITY_BALANCED,
            super::Quality::Is(Preset::High) => crate::pages::lod::QUALITY_HIGH,
        };
        let pressed = self.required();
        let can_build = available(&generate_command(&s.instance().unwrap_or_default()))
            && self.extras.applying.is_none();
        let row_sub = match &s.far {
            Far::Building => {
                if s.far_phase.is_empty() {
                    ST_ENGINE_WORKING.to_owned()
                } else {
                    crate::pages::lod::step_text(&s.far_phase).to_owned()
                }
            }
            Far::Later => LOD_LATER_SUB.to_owned(),
            Far::Undecided if !can_build && self.extras.applying.is_none() => {
                BUILD_WAITING.to_owned()
            }
            _ => estimate.clone(),
        };
        let status = match &s.far {
            Far::Built => (StatusKind::Ok, ST_BUILT.to_owned()),
            Far::Building => (StatusKind::Run, super::ST_BUILDING.to_owned()),
            Far::Later => (StatusKind::Wait, super::ST_LATER.to_owned()),
            Far::Failed(_) => (StatusKind::Fail, super::ST_BUILD_FAILED.to_owned()),
            Far::Undecided => (StatusKind::Off, ST_NOT_BUILT.to_owned()),
        };
        let progress = match &s.far {
            Far::Building => Some(ProgressView {
                pct: s.far_percent.map_or(0.0, f32::from),
                stage: None,
                done: false,
                indeterminate: s.far_percent.is_none(),
                doing: None,
                err: false,
            }),
            Far::Built => Some(ProgressView {
                pct: 100.0,
                stage: None,
                done: true,
                indeterminate: false,
                doing: None,
                err: false,
            }),
            _ => None,
        };
        let failed = match &s.far {
            Far::Failed(why) => Some(NoticeView {
                kind: NoticeKind::Err,
                text: LOD_FAILED.what.to_owned(),
                details: Some(format!("{}\n{why}", LOD_FAILED.detail)),
            }),
            _ => None,
        };
        LodStepView {
            waits,
            state,
            q: match self.extras.preset {
                super::Quality::Is(Preset::Performance) => Quality::Performance,
                super::Quality::Is(Preset::High) => Quality::High,
                _ => Quality::Balanced,
            },
            sub: format!("{}{}", super::LOD_SUB, estimate),
            quality: QualityView {
                presets: PRESETS
                    .iter()
                    .map(|r| (r.preset, r.name.to_owned()))
                    .collect(),
                chosen,
                sub: blurb.to_owned(),
                enabled: known && self.extras.applying.is_none() && !building,
            },
            row: LodRow {
                sub: row_sub,
                status,
                build: (s.far != Far::Built && !building).then_some(BuildButton {
                    enabled: can_build,
                    nudge: pressed,
                }),
                stop: building,
            },
            progress,
            failed,
        }
    }

    /// What setup made, one row per part.
    fn done_rows(&self, cx: &PageCx<'_>) -> Vec<DoneRow> {
        let s = &self.state;
        let storage = match (s.free_gb(), s.low_space()) {
            (Some(g), true) => (StatusKind::Warn, ST_FREE.replace("{n}", &g.to_string())),
            (Some(g), false) => (StatusKind::Ok, ST_FREE.replace("{n}", &g.to_string())),
            (None, _) if s.space == Fetch::Loading => (StatusKind::Run, ST_READING.to_owned()),
            (None, _) => (StatusKind::Wait, ST_FREE_UNKNOWN.to_owned()),
        };
        let engine = cx.shell.engine_version.clone().unwrap_or_else(|| {
            super::engine_built_in(raul_core::build_info::development()).to_owned()
        });
        vec![
            DoneRow {
                name: ROW_DONE_GAME.to_owned(),
                status: (StatusKind::Ok, ST_FOUND.to_owned()),
            },
            DoneRow {
                name: ROW_DONE_STORAGE.to_owned(),
                status: storage,
            },
            DoneRow {
                name: ROW_ENGINE.to_owned(),
                status: (StatusKind::Ok, engine),
            },
            DoneRow {
                name: ROW_DONE_TTW.to_owned(),
                status: if s.want_ttw() {
                    (StatusKind::Ok, ST_ADDED.to_owned())
                } else {
                    (StatusKind::Wait, ST_NOT_ADDED.to_owned())
                },
            },
            DoneRow {
                name: ROW_DONE_PROFILE.to_owned(),
                status: (StatusKind::Ok, s.named_profile(&cx.shell.active_profile)),
            },
            DoneRow {
                name: ROW_DONE_LOD.to_owned(),
                status: if s.far == Far::Built {
                    (StatusKind::Ok, ST_BUILT.to_owned())
                } else {
                    (StatusKind::Wait, DONE_NOT_BUILT.to_owned())
                },
            },
        ]
    }
}

/// Where a game folder is, in the words of the found line.
fn where_of(path: &str) -> String {
    if path.contains("SteamLibrary") || path.contains("Steam") || path.contains("steam") {
        "your Steam library".to_owned()
    } else if path.contains("GOG") || path.contains("gog") {
        "GOG Galaxy".to_owned()
    } else if path.contains("Epic") {
        "Epic Games".to_owned()
    } else {
        "that folder".to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_guessed_search_slows_down_and_never_ends() {
        assert!(guessed(0.0) < guessed(1.0));
        assert!(guessed(1.0) < guessed(10.0));
        assert!(guessed(10_000.0) <= 0.95);
        assert!(guessed(-5.0) >= 0.02);
    }

    #[test]
    fn a_game_folder_is_said_by_its_storefront() {
        assert_eq!(
            where_of("/steamapps/common/Fallout New Vegas"),
            "your Steam library"
        );
        assert_eq!(where_of("C:/GOG Games/FNV"), "GOG Galaxy");
        assert_eq!(where_of("D:/Epic Games/FNV"), "Epic Games");
        assert_eq!(where_of("/somewhere"), "that folder");
    }
}
