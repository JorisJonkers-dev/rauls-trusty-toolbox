// SPDX-License-Identifier: GPL-3.0-only
//! What the LOD page shows, as plain view data built once a frame from its state: the bar (its status, its tabs and
//! its actions) and the body of the current tab. A pure function of the page's state, tested without drawing;
//! [`super::ui`] draws it and answers with [`Event`]s.

use super::{
    APPLYING, BUILD_LOD, COST_UNKNOWN, DONE_CURRENT, ESTIMATE, FarState, GENERATE_HOVER, Lod,
    MANAGE, PROGRESS_WAITING, QUALITY_BALANCED, QUALITY_CUSTOM, QUALITY_FAILED, QUALITY_HIGH,
    QUALITY_PERFORMANCE, QUALITY_UNKNOWN, REBUILD_LOD, STATUS_STOPPING, STOP, STOP_AGAIN,
    SUB_MATCHES, SUB_MATCHES_ONE, SUB_NEVER, SUB_STALE_MAY, SUB_UNFINISHED, done_line,
    estimate_hover, overall_fraction, step_text,
};
use crate::catalogue::SHELL_ERRORS;
use crate::pages::lod_settings::view::{ProblemView, TuneView};
use crate::pages::parts::page_acts::Act;
use crate::pages::settings::without_command_hints;
use crate::ui::lod_hero::LodState;
use crate::ui::picture::Quality;
use crate::ui::status::Kind as StatusKind;
use crate::ui::types::{IconName, TimeBar};
use raul_ui_model::events::Status;
use raul_ui_model::pages::lod::{Phase, STAGES, stage_of};
use raul_ui_model::pages::lod_quality::{PRESETS, Preset, preset_of};

crate::texts!(VIEW_TEXTS {
    DISTANT_LAND = "Distant land";
    BUILDING_HEAD = "Building distant land";
    FACT_BUILT = "Built";
    FACT_QUALITY = "Quality";
    FACT_SIZE = "Size";
    FACT_MODS = "Plugins";
    TYPES_TITLE = "Distant land by type";
    TYPE_TERRAIN = "Terrain";
    TYPE_OBJECTS = "Objects";
    TYPE_TREES = "Trees";
    TYPE_DONE = "Done";
    TYPE_BUILDING = "Building\u{2026}";
    TYPE_QUEUED = "Queued";
    TYPE_NOT_BUILT = "Not built";
    TYPE_STALE = "Out of date";
    TYPES_COUNT = "{done} of {total}";
    TAB_BUILD = "Build";
    TAB_SETTINGS = "Settings";
    TAB_PLUGINS = "Plugins";
    TAB_HISTORY = "History";
    PLUGINS_INCLUDED = "{n} plugins included";
    PLUGINS_INCLUDED_ONE = "1 plugin included";
    PLUGINS_NONE = "Plugins";
    PLUGINS_LEFT_OUT = "{n} left out";
    PLUGINS_ALL = "Every plugin is in the build.";
    PLUGINS_DOT = "Some plugins are left out of the build";
    BUILDS = "Builds";
    CURRENT = "current";
    PLUGINS_N = "{n} plugins";
    PLUGIN_ONE = "1 plugin";
    NO_BUILD = "No build yet.";
    SHOW_ADVANCED = "Show advanced settings";
    PRESET = "Preset";
    LOD_QUALITY = "LOD quality";
    SIZE_AND_TIME = "Size and time";
    LAST_BUILD_ROW = "Last build";
    STEP_LINE = "Step {n} of {m} \u{b7} {name}";
});

/// The tabs of the page (`FarPage.vue`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Tab {
    /// The picture of the LOD and the distant land by type.
    #[default]
    Build,
    /// The quality, the fine-tune values and the advanced settings.
    Settings,
    /// What is in the build and what is left out.
    Plugins,
    /// The builds.
    History,
}

impl Tab {
    /// Every tab, in the order of the bar.
    pub const ALL: [Tab; 4] = [Tab::Build, Tab::Settings, Tab::Plugins, Tab::History];

    /// The id the tab strip keeps it by.
    pub fn id(self) -> &'static str {
        match self {
            Tab::Build => "b",
            Tab::Settings => "s",
            Tab::Plugins => "p",
            Tab::History => "h",
        }
    }

    /// The tab of an id.
    pub fn of(id: &str) -> Option<Tab> {
        Tab::ALL.into_iter().find(|t| t.id() == id)
    }

    /// Its words.
    pub fn label(self) -> &'static str {
        match self {
            Tab::Build => TAB_BUILD,
            Tab::Settings => TAB_SETTINGS,
            Tab::Plugins => TAB_PLUGINS,
            Tab::History => TAB_HISTORY,
        }
    }
}

/// An action of the bar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Do {
    /// Build (or rebuild) the LOD: asks first.
    Build,
    /// Cancel the running build: asks first.
    Cancel,
    /// Ask a stopping build to stop again.
    StopAgain,
    /// Open the Mod the LOD lives in on the Installed page.
    Manage,
}

/// What the person did in the page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Event {
    /// Another tab was chosen.
    Tab(Tab),
    /// An action of the bar was pressed.
    Do(Do),
    /// A quality preset was chosen.
    Preset(Preset),
    /// Try the read of the quality settings again.
    RetrySettings,
    /// Try the read of the plan again.
    RetryPlan,
    /// Open Settings, to choose the storage folder.
    OpenSettings,
    /// Open the Load order page.
    OpenLoadOrder,
    /// Open the Collections page.
    OpenCollections,
    /// Show or hide the advanced settings.
    Advanced,
}

/// The status in the bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusView {
    /// Its mark; none for plain words.
    pub kind: Option<StatusKind>,
    /// Its words.
    pub label: String,
}

/// The bar of the page.
#[derive(Debug, Clone, PartialEq)]
pub struct BarView {
    /// The current tab.
    pub tab: Tab,
    /// How the LOD stands; none without an Instance.
    pub status: Option<StatusView>,
    /// The mods are being checked against the LOD: said beside the status.
    pub checking: bool,
    /// The main button.
    pub main: Option<(Do, Act)>,
    /// The other actions, in the menu.
    pub rest: Vec<(Do, Act)>,
    /// Why the Plugins tab has an attention dot.
    pub plugins_dot: Option<String>,
    /// The History tab counts a build.
    pub history_count: bool,
    /// On the Settings tab: whether the advanced settings are shown.
    pub advanced: Option<bool>,
}

/// The body of the page.
#[derive(Debug, Clone, PartialEq)]
pub enum BodyView {
    /// There is no Instance to build for.
    NoInstance,
    /// The current tab.
    Tab(Box<TabView>),
}

/// The current tab and what stands over it.
#[derive(Debug, Clone, PartialEq)]
pub struct TabView {
    /// The last problem.
    pub problem: Option<ProblemView>,
    /// The plan could not be read: a way to try again.
    pub retry: bool,
    /// The tab itself.
    pub content: Content,
}

/// What a tab shows.
#[derive(Debug, Clone, PartialEq)]
pub enum Content {
    /// The picture and the types.
    Build(Box<BuildView>),
    /// The quality and the settings.
    Settings(Box<SettingsView>),
    /// The plugins.
    Plugins(PluginsView),
    /// The builds.
    History(Option<HistoryView>),
}

/// The Build tab.
#[derive(Debug, Clone, PartialEq)]
pub struct BuildView {
    /// The plan is being read.
    pub reading: bool,
    /// The picture of the LOD.
    pub hero: Option<HeroView>,
    /// The distant land by type.
    pub types: Option<TypesView>,
}

/// The picture of the LOD (`UiLodHero`).
#[derive(Debug, Clone, PartialEq)]
pub struct HeroView {
    /// How the LOD stands.
    pub st: LodState,
    /// The quality it is drawn for.
    pub q: Quality,
    /// The bold line.
    pub head: String,
    /// The line of explanation.
    pub sub: Option<String>,
    /// What is known of the build.
    pub facts: Vec<(String, String)>,
    /// The state as a chip beside the head; none while a build runs.
    pub chip: Option<(StatusKind, String)>,
    /// The bar of the running build.
    pub job: Option<TimeBar>,
}

/// The "Distant land by type" group.
#[derive(Debug, Clone, PartialEq)]
pub struct TypesView {
    /// How many are done.
    pub chip: String,
    /// The rows.
    pub rows: Vec<TypeRow>,
}

/// One type of distant land.
#[derive(Debug, Clone, PartialEq)]
pub struct TypeRow {
    /// Its name.
    pub name: &'static str,
    /// How far it is, 0 to 1.
    pub p: f32,
    /// Whether it is done.
    pub done: bool,
    /// Its mark.
    pub kind: StatusKind,
    /// Its words.
    pub text: &'static str,
}

/// The Settings tab: the quality; the options follow in `tune`.
#[derive(Debug, Clone, PartialEq)]
pub struct SettingsView {
    /// The quality section.
    pub quality: QualityView,
    /// The fine-tune and the advanced settings.
    pub tune: TuneView,
}

/// The Quality section.
#[derive(Debug, Clone, PartialEq)]
pub struct QualityView {
    /// The preset the settings stand for ("Custom" for none), "" while it is not known.
    pub value: String,
    /// The presets to choose from.
    pub opts: Vec<String>,
    /// What the chosen quality means; nothing while something else is said.
    pub help: String,
    /// What is going on: the settings are read, or a preset is written.
    pub status: Option<String>,
    /// That the quality settings could not be read, and why.
    pub err: Option<String>,
    /// The presets can be chosen.
    pub enabled: bool,
    /// What the next build will cost with these settings.
    pub estimate: String,
    /// What the words of the estimate say on hover.
    pub estimate_hover: &'static str,
    /// The size of the last build.
    pub last_build: Option<String>,
}

/// The Plugins tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PluginsView {
    /// How many are in.
    pub title: String,
    /// How many are left out.
    pub chip: Option<String>,
    /// The plugins left out and why.
    pub left: Vec<(String, String)>,
}

/// The one build of the History tab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HistoryView {
    /// Its quality and its plugins.
    pub name: String,
    /// When it was built.
    pub ago: String,
    /// Its size, when known.
    pub size: Option<String>,
}

/// The view of the page.
#[derive(Debug, Clone, PartialEq)]
pub struct View {
    /// The bar.
    pub bar: BarView,
    /// The body.
    pub body: BodyView,
}

/// The picture's quality for a preset.
fn picture_quality(preset: Preset) -> Quality {
    match preset {
        Preset::Performance => Quality::Performance,
        Preset::Balanced => Quality::Balanced,
        Preset::High => Quality::High,
    }
}

/// The names of the five stages of a build.
const STAGE_NAMES: [&str; STAGES] = [
    "Reading your mods",
    "Terrain",
    "Objects",
    "Trees",
    "Packing",
];

impl Lod {
    /// The view of the page now.
    pub(super) fn current_view(&self) -> View {
        View {
            bar: self.bar_view(),
            body: self.body_view(),
        }
    }

    fn running(&self) -> bool {
        matches!(self.state.phase, Phase::Generating | Phase::Stopping)
    }

    /// The status of the bar: the state in the colour of its mark.
    fn status_view(&self) -> Option<StatusView> {
        self.state.instance.as_ref()?;
        let label = self.state_word().to_owned();
        Some(StatusView {
            kind: self.state_kind(),
            label,
        })
    }

    /// The mark of the state: orange until it is built, teal while it builds, green when it is current, red when a
    /// run did not finish; none while the plan is read.
    pub(super) fn state_kind(&self) -> Option<StatusKind> {
        match self.state.phase {
            Phase::NoInstance => None,
            Phase::Planning if self.state.plan.is_none() => None,
            Phase::Generating | Phase::Stopping | Phase::Planned | Phase::Planning => {
                Some(match self.far_state() {
                    FarState::Never | FarState::Stale | FarState::MayBeStale => StatusKind::Warn,
                    FarState::Building => StatusKind::Run,
                    FarState::Done => StatusKind::Ok,
                    FarState::Unfinished => StatusKind::Err,
                })
            }
        }
    }

    pub(super) fn bar_view(&self) -> BarView {
        let main = self.main_act();
        let mut rest = Vec::new();
        if self.built_mod().is_some() && !self.running() {
            rest.push((Do::Manage, Act::new(MANAGE).icon(IconName::Mods)));
        }
        BarView {
            tab: self.tab,
            status: self.status_view(),
            checking: self.checking(),
            main,
            rest,
            plugins_dot: (!self.left_out.is_empty()).then(|| PLUGINS_DOT.to_owned()),
            history_count: self.built_mod().is_some() || self.facts().built.is_some(),
            advanced: (self.tab == Tab::Settings && self.state.instance.is_some())
                .then_some(self.tune.state.advanced_open),
        }
    }

    /// The one main button: build, or cancel the build that runs.
    fn main_act(&self) -> Option<(Do, Act)> {
        self.state.instance.as_ref()?;
        match self.state.phase {
            Phase::Generating => Some((Do::Cancel, Act::new(STOP))),
            // The run ends at its next safe point; until it does, the ask can be repeated.
            Phase::Stopping => Some((Do::StopAgain, Act::new(STOP_AGAIN))),
            Phase::Planning | Phase::Planned if self.state.plan.is_some() => {
                let (label, icon) = if self.far_state() == FarState::Never {
                    (BUILD_LOD, IconName::Play)
                } else {
                    (REBUILD_LOD, IconName::Refresh)
                };
                // While the page re-plans (on a return) the last plan still stands: the button stays, disabled,
                // instead of blinking out with the old numbers still showing.
                let enabled = self.state.phase == Phase::Planned && !self.applying_now();
                Some((
                    Do::Build,
                    Act::new(label)
                        .icon(icon)
                        .title(GENERATE_HOVER)
                        .dis(!enabled),
                ))
            }
            _ => None,
        }
    }

    pub(super) fn body_view(&self) -> BodyView {
        if self.state.instance.is_none() {
            return BodyView::NoInstance;
        }
        let content = match self.tab {
            Tab::Build => Content::Build(Box::new(self.build_view())),
            Tab::Settings => Content::Settings(Box::new(SettingsView {
                quality: self.quality_view(),
                tune: self.tune.view(),
            })),
            Tab::Plugins => Content::Plugins(self.plugins_view()),
            Tab::History => Content::History(self.history_view()),
        };
        BodyView::Tab(Box::new(TabView {
            problem: self.problem_view(),
            retry: self.state.phase == Phase::Planned
                && (self.state.plan.is_none() || self.plan_unread()),
            content,
        }))
    }

    /// The problem of the last step, in the words of its catalogue entry.
    pub(super) fn problem_view(&self) -> Option<ProblemView> {
        let p = self.state.problem.as_ref()?;
        let e = super::ERRORS
            .iter()
            .chain(SHELL_ERRORS)
            .chain(crate::pages::settings::ERRORS)
            .find(|e| e.id == p.id)
            .copied()
            .unwrap_or(super::GENERATE_FAILED);
        Some(ProblemView {
            what: e.what.to_owned(),
            details: format!("{}\n{}", e.detail, without_command_hints(&p.cause)),
        })
    }

    /// The quality the picture is drawn for: the settings now, else the last build's.
    fn picture_preset(&self) -> Preset {
        self.settings
            .as_ref()
            .and_then(preset_of)
            .or(self.built_preset)
            .unwrap_or(Preset::Balanced)
    }

    fn build_view(&self) -> BuildView {
        let reading = self.state.phase == Phase::Planning && self.state.plan.is_none();
        let running = self.running();
        // A problem takes the place of the picture, except while a run goes on.
        let hero =
            (!reading && (running || self.state.problem.is_none())).then(|| self.hero_view());
        BuildView {
            reading,
            hero,
            types: self.state.plan.is_some().then(|| self.types_view()),
        }
    }

    fn hero_view(&self) -> HeroView {
        let state = self.far_state();
        let s = &self.state;
        let stopping = s.phase == Phase::Stopping;
        let st = match state {
            FarState::Done => LodState::Ok,
            FarState::Never => LodState::Never,
            FarState::Building => LodState::Building,
            FarState::Stale | FarState::MayBeStale | FarState::Unfinished => LodState::Stale,
        };
        let q = picture_quality(self.picture_preset());
        if state == FarState::Building {
            let head = if stopping {
                STATUS_STOPPING
            } else if s.progress.phase.is_empty() {
                BUILDING_HEAD
            } else {
                step_text(&s.progress.phase)
            };
            return HeroView {
                st,
                q,
                head: head.to_owned(),
                sub: None,
                facts: Vec::new(),
                chip: None,
                job: Some(self.job_bar()),
            };
        }
        let plugins = s.plan.as_ref().map(|p| p.plugins);
        let sub = match state {
            FarState::Never => SUB_NEVER.to_owned(),
            FarState::Done => match (
                s.outcome.as_ref().filter(|o| o.status == Status::Success),
                plugins,
            ) {
                (Some(o), _) if o.up_to_date => DONE_CURRENT.to_owned(),
                (Some(o), _) => done_line(o),
                (None, Some(1)) => SUB_MATCHES_ONE.to_owned(),
                (None, Some(n)) => SUB_MATCHES.replace("{n}", &n.to_string()),
                (None, None) => super::CURRENT_STATUS.to_owned(),
            },
            FarState::Stale => self.stale_line(),
            FarState::MayBeStale => SUB_STALE_MAY.to_owned(),
            FarState::Unfinished => SUB_UNFINISHED.to_owned(),
            FarState::Building => String::new(),
        };
        let facts = self.facts();
        let mut list = Vec::new();
        if let Some(built) = facts.built {
            list.push((FACT_BUILT.to_owned(), built));
        }
        if let Some(quality) = facts.quality {
            list.push((FACT_QUALITY.to_owned(), quality.to_owned()));
        }
        if let Some(size) = facts.size {
            list.push((FACT_SIZE.to_owned(), size));
        }
        if let Some(n) = self.built.as_ref().and_then(|b| b.plugins) {
            list.push((FACT_MODS.to_owned(), n.to_string()));
        }
        HeroView {
            st,
            q,
            head: DISTANT_LAND.to_owned(),
            sub: Some(sub),
            facts: list,
            chip: self.state_kind().map(|k| (k, self.state_word().to_owned())),
            job: None,
        }
    }

    /// The bar of the running build: the step it is at, the time taken and the time left.
    fn job_bar(&self) -> TimeBar {
        let job = self.job_progress();
        let p = &self.state.progress;
        let label = match stage_of(&p.phase) {
            Some(stage) => STEP_LINE
                .replace("{n}", &(stage + 1).to_string())
                .replace("{m}", &STAGES.to_string())
                .replace("{name}", STAGE_NAMES[stage.min(STAGES - 1)]),
            None if p.phase.is_empty() => PROGRESS_WAITING.to_owned(),
            None => String::new(),
        };
        let pct = job
            .fraction
            .map_or(0.0, |f| (f * 100.0).round().clamp(0.0, 100.0));
        TimeBar {
            label: Some(label),
            pct: Some(pct),
            total: Some(100.0),
            left: job.elapsed.map(raul_ui_model::progress::clock),
            right: Some(job.left.words()),
            ind: job.fraction.is_none(),
            ..TimeBar::default()
        }
    }

    fn types_view(&self) -> TypesView {
        let Some(plan) = &self.state.plan else {
            return TypesView {
                chip: String::new(),
                rows: Vec::new(),
            };
        };
        let far = self.far_state();
        let at = if far == FarState::Building {
            stage_of(&self.state.progress.phase)
        } else {
            None
        };
        let within = overall_fraction(&self.state.progress).map_or(0.0, |f| {
            let done = at.map_or(0.0, |s| f32::from(u8::try_from(s).unwrap_or(0)));
            (f * f32::from(u8::try_from(STAGES).unwrap_or(1)) - done).clamp(0.0, 1.0)
        });
        let types = [
            (plan.terrain, TYPE_TERRAIN, 1),
            (plan.objects, TYPE_OBJECTS, 2),
            (plan.trees, TYPE_TREES, 3),
        ];
        let rows: Vec<TypeRow> = types
            .into_iter()
            .filter(|(on, _, _)| *on)
            .map(|(_, name, stage)| {
                let (p, done, kind, text) = match (far, at) {
                    (FarState::Building, Some(now)) if stage < now => {
                        (1.0, true, StatusKind::Ok, TYPE_DONE)
                    }
                    (FarState::Building, Some(now)) if stage == now => {
                        (within, false, StatusKind::Run, TYPE_BUILDING)
                    }
                    (FarState::Building, _) => (0.0, false, StatusKind::Wait, TYPE_QUEUED),
                    (FarState::Done, _) => (1.0, true, StatusKind::Ok, TYPE_DONE),
                    (FarState::Stale | FarState::MayBeStale, _) => {
                        (1.0, false, StatusKind::Warn, TYPE_STALE)
                    }
                    (FarState::Never | FarState::Unfinished, _) => {
                        (0.0, false, StatusKind::Wait, TYPE_NOT_BUILT)
                    }
                };
                TypeRow {
                    name,
                    p,
                    done,
                    kind,
                    text,
                }
            })
            .collect();
        let done = rows.iter().filter(|r| r.done).count();
        TypesView {
            chip: TYPES_COUNT
                .replace("{done}", &done.to_string())
                .replace("{total}", &rows.len().to_string()),
            rows,
        }
    }

    fn quality_view(&self) -> QualityView {
        let chosen = self.settings.as_ref().map(preset_of);
        let value = match (chosen, self.built_preset) {
            (Some(Some(p)), _) | (None, Some(p)) => p.name().to_owned(),
            (Some(None), _) => super::super::lod_settings::CUSTOM.to_owned(),
            (None, None) => String::new(),
        };
        let mut opts: Vec<String> = PRESETS.iter().map(|r| r.name.to_owned()).collect();
        if chosen == Some(None) {
            opts.push(super::super::lod_settings::CUSTOM.to_owned());
        }
        let loading = self.settings.is_none() && self.settings_problem.is_none();
        let status = if self.applying_now() {
            Some(APPLYING.to_owned())
        } else if loading {
            Some(QUALITY_UNKNOWN.to_owned())
        } else {
            None
        };
        let help = if status.is_some() || self.settings_problem.is_some() {
            String::new()
        } else {
            match chosen.flatten().or(self.built_preset) {
                _ if chosen == Some(None) => QUALITY_CUSTOM,
                Some(Preset::Performance) => QUALITY_PERFORMANCE,
                Some(Preset::Balanced) => QUALITY_BALANCED,
                Some(Preset::High) => QUALITY_HIGH,
                None => QUALITY_UNKNOWN,
            }
            .to_owned()
        };
        QualityView {
            value,
            opts,
            help,
            status,
            err: self
                .settings_problem
                .as_ref()
                .map(|why| format!("{QUALITY_FAILED} {why}")),
            enabled: !self.state.busy() && !self.applying_now(),
            estimate: self.estimate.as_ref().map_or_else(
                || COST_UNKNOWN.to_owned(),
                |e| ESTIMATE.replace("{words}", &e.words()),
            ),
            estimate_hover: estimate_hover(self.estimate.as_ref()),
            // The size of the last build stands beside the size these settings would make: the estimate is about the
            // settings alone, never about what was built (C8).
            last_build: self.facts().size,
        }
    }

    fn plugins_view(&self) -> PluginsView {
        let left: Vec<(String, String)> = self
            .left_out
            .iter()
            .map(|l| (l.plugin.clone(), l.words()))
            .collect();
        let title = match self.state.plan.as_ref().map(|p| p.plugins) {
            Some(1) => PLUGINS_INCLUDED_ONE.to_owned(),
            Some(n) => PLUGINS_INCLUDED.replace("{n}", &n.saturating_sub(left.len()).to_string()),
            None => PLUGINS_NONE.to_owned(),
        };
        PluginsView {
            title,
            chip: (!left.is_empty())
                .then(|| PLUGINS_LEFT_OUT.replace("{n}", &left.len().to_string())),
            left,
        }
    }

    fn history_view(&self) -> Option<HistoryView> {
        let facts = self.facts();
        if facts.built.is_none() && self.built_mod().is_none() {
            return None;
        }
        // What no build record holds is left out of the name rather than guessed from the settings as they stand.
        let plugins = self
            .built
            .as_ref()
            .and_then(|b| b.plugins)
            .map(|n| match n {
                1 => PLUGIN_ONE.to_owned(),
                n => PLUGINS_N.replace("{n}", &n.to_string()),
            });
        let parts: Vec<String> = facts
            .quality
            .map(str::to_owned)
            .into_iter()
            .chain(plugins)
            .collect();
        let name = if parts.is_empty() {
            DISTANT_LAND.to_owned()
        } else {
            parts.join(" \u{b7} ")
        };
        Some(HistoryView {
            name,
            ago: facts
                .built
                .unwrap_or_else(|| super::DETAIL_NEVER.to_owned()),
            size: facts.size,
        })
    }
}
