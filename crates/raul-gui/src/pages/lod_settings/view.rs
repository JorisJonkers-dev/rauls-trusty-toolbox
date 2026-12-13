// SPDX-License-Identifier: GPL-3.0-only
//! What the Settings tab of the LOD page shows of the LOD settings, as plain view data built from the controller's
//! state (`LodSettings`): the Fine-tune rows and the Advanced rows. A pure function of the state, tested without
//! drawing; [`super::ui`] draws it.

use super::{
    LIST_HINT, LodSettings, NOT_RESTORED, NOT_SAVED, SCALES_HINT, UNREADABLE, default_text,
    warning_text,
};
use crate::pages::settings::without_command_hints;
use raul_drivers::lod::settings::descriptor;
use raul_ui_model::pages::lod_quality::{
    TEXTURE_SIZES, TREE_DENSITIES, density_choice, texture_size, tree_density,
};
use raul_ui_model::pages::lod_settings::{Doc, Kind};
use raul_ui_model::pages::settings::{Fetch, Save};

/// A problem as the page tells it: what went wrong, and the plain detail with what the command said.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProblemView {
    /// What went wrong.
    pub what: String,
    /// The plain detail, then what the command said.
    pub details: String,
}

impl ProblemView {
    fn of(e: &crate::catalogue::ErrorText, said: &str) -> Self {
        Self {
            what: e.what.to_owned(),
            details: format!("{}\n{}", e.detail, without_command_hints(said)),
        }
    }
}

/// The settings of the tab, in the state of their read.
#[derive(Debug, Clone, PartialEq)]
pub enum TuneBody {
    /// The options are being read.
    Reading,
    /// The read did not work.
    Failed(ProblemView),
    /// The options are read.
    Ready(Box<ReadyView>),
}

/// The tab's settings.
#[derive(Debug, Clone, PartialEq)]
pub struct TuneView {
    /// A run of the Profile is going: changes apply to the next one.
    pub run_note: bool,
    /// The rest.
    pub body: TuneBody,
}

/// The settings of a read document.
#[derive(Debug, Clone, PartialEq)]
pub struct ReadyView {
    /// The Fine-tune rows.
    pub fine: FineView,
    /// Why the last Restore defaults or Undo restore did not work.
    pub restore_problem: Option<ProblemView>,
    /// The Advanced rows, while the bar shows them.
    pub advanced: Option<AdvView>,
}

/// The Fine-tune rows (`UiSetSection` "Fine-tune").
#[derive(Debug, Clone, PartialEq)]
pub struct FineView {
    /// The texture size every level has now, "" when the levels differ.
    pub texture: String,
    /// The sizes to choose from.
    pub textures: Vec<String>,
    /// The tree density now and the densities to choose from; none when the generator does not list the option.
    pub trees: Option<(String, Vec<String>)>,
    /// Something is being written: the choices wait.
    pub busy: bool,
    /// Why the last texture size change did not work.
    pub problem: Option<ProblemView>,
    /// Restore defaults has something to restore.
    pub restorable: bool,
    /// Undo restore is offered.
    pub can_undo: bool,
}

/// The Advanced section.
#[derive(Debug, Clone, PartialEq)]
pub struct AdvView {
    /// The person said they understand: the risky rows are unlocked.
    pub understood: bool,
    /// The preference could not be written: the box is ticked for this visit only.
    pub prefs_note: bool,
    /// The rows, the free ones first.
    pub rows: Vec<AdvRow>,
}

/// How a row stands in its save.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    /// Nothing is said.
    None,
    /// The file sets it.
    Changed,
    /// It is being saved.
    Saving,
    /// The save did not work.
    NotSaved,
}

/// One advanced setting.
#[derive(Debug, Clone, PartialEq)]
pub struct AdvRow {
    /// The index of its field in the controller.
    pub at: usize,
    /// Its name; for a terrain level the level comes first.
    pub label: String,
    /// What the control is called to assistive technology: the option's own name.
    pub control: String,
    /// What it does, its default and how to write it.
    pub help: String,
    /// What is wrong with it: the generator's warnings, a save that did not work.
    pub err: Option<String>,
    /// A switch (with its state) in place of a text field.
    pub switch: Option<bool>,
    /// Its save.
    pub mark: Mark,
    /// It cannot be changed now.
    pub locked: bool,
}

/// The settings the Advanced section lists first: they only choose what is built, and are never locked.
const FREE: [&str; 12] = [
    "worlds",
    "output.terrain",
    "output.land_textures",
    "output.water",
    "output.objects",
    "output.trees",
    "inclusion.exclude_plugins",
    "inclusion.only_plugins",
    "inclusion.exclude_records",
    "inclusion.exclude_models",
    "threads",
    "memory_mib",
];

/// The risky settings, locked until the person says they understand.
const LOCKED: [&str; 10] = [
    "allow_in_repo",
    "objects.drop_under_terrain",
    "objects.drop_under_water",
    "objects.far_glow",
    "terrain.drop_under_water",
    "terrain.water_walls",
    "terrain.water_shared_vertices",
    "terrain.water_polygons",
    "terrain.texture_scales",
    "output.pack",
];

/// The fields of each terrain level, in the order they are listed.
const LEVEL_FIELDS: [&str; 6] = [
    "quality",
    "max_vertices",
    "diffuse_size",
    "normal_size",
    "specular_alpha",
    "skirts",
];

impl LodSettings {
    /// The view of the settings now.
    pub fn view(&self) -> TuneView {
        let body = match &self.state.doc {
            Fetch::Idle | Fetch::Loading => TuneBody::Reading,
            Fetch::Failed(why) => TuneBody::Failed(ProblemView::of(&UNREADABLE, why)),
            Fetch::Ready(doc) => TuneBody::Ready(Box::new(ReadyView {
                fine: self.fine_view(doc),
                restore_problem: self
                    .state
                    .problem
                    .as_deref()
                    .map(|why| ProblemView::of(&NOT_RESTORED, why)),
                advanced: self.state.advanced_open.then(|| self.adv_view(doc)),
            })),
        };
        TuneView {
            run_note: self.state.run_in_progress(),
            body,
        }
    }

    fn fine_view(&self, doc: &Doc) -> FineView {
        let texture = texture_size(doc).map_or_else(String::new, |n| n.to_string());
        FineView {
            texture,
            textures: TEXTURE_SIZES.iter().map(u32::to_string).collect(),
            trees: tree_density(doc).map(|now| {
                let names: Vec<String> = TREE_DENSITIES
                    .iter()
                    .map(|(name, _)| (*name).to_owned())
                    .collect();
                let at = density_choice(now).map(|i| names[i].clone());
                (at.unwrap_or_default(), names)
            }),
            busy: self.state.saving() || self.texture.is_some(),
            problem: self
                .texture_problem
                .as_deref()
                .map(|why| ProblemView::of(&super::TEXTURE_FAILED, why)),
            restorable: !self.state.restorable().is_empty(),
            can_undo: self.state.can_undo(),
        }
    }

    fn adv_view(&self, doc: &Doc) -> AdvView {
        let tier1 = |k: &&str| descriptor(k).is_some_and(|d| d.tier == 1);
        let free = FREE.into_iter().filter(tier1);
        let locked = LOCKED.iter().copied();
        let levels = raul_drivers::lod::settings::LEVELS
            .into_iter()
            .flat_map(|n| LEVEL_FIELDS.iter().map(move |f| format!("levels.{n}.{f}")));
        let unlocked = self.state.understood;
        let mut rows = Vec::new();
        for key in free {
            rows.extend(self.adv_row(doc, key, true));
        }
        for key in locked {
            rows.extend(self.adv_row(doc, key, unlocked));
        }
        for key in levels {
            rows.extend(self.adv_row(doc, &key, unlocked));
        }
        AdvView {
            understood: self.state.understood,
            prefs_note: self.prefs_note,
            rows,
        }
    }

    fn adv_row(&self, doc: &Doc, key: &str, enabled: bool) -> Option<AdvRow> {
        let at = self.index(key)?;
        let f = &self.state.fields[at];
        let d = descriptor(key);
        let help = d.map_or("", |d| d.help);
        let hint = match f.row.kind {
            Kind::Scales => SCALES_HINT,
            Kind::Names | Kind::Records => LIST_HINT,
            _ => "",
        };
        let default = if f.row.kind == Kind::Switch {
            String::new()
        } else {
            default_text(&f.row)
        };
        let tail: Vec<&str> = [default.as_str(), hint]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect();
        let help = [help, &tail.join(" \u{b7} ")]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" ");
        let mut errs: Vec<String> = doc
            .warnings
            .iter()
            .filter(|w| w.key == key)
            .map(|w| match &w.value {
                Some(v) => format!("{v}: {}", warning_text(w)),
                None => warning_text(w),
            })
            .collect();
        if let Save::Refused(why) | Save::Failed(why) = &f.save {
            errs.push(format!(
                "{}. {}",
                NOT_SAVED.what,
                without_command_hints(why)
            ));
        }
        let mark = match &f.save {
            Save::Saving => Mark::Saving,
            Save::Refused(_) | Save::Failed(_) => Mark::NotSaved,
            Save::Idle if f.row.overridden => Mark::Changed,
            Save::Idle => Mark::None,
        };
        Some(AdvRow {
            at,
            label: shown_name_in_row(key),
            control: d.map_or_else(|| key.to_owned(), |d| d.label.to_owned()),
            help,
            err: (!errs.is_empty()).then(|| errs.join(" ")),
            switch: (f.row.kind == Kind::Switch).then(|| f.draft == "true"),
            mark,
            locked: !enabled || self.state.saving(),
        })
    }
}

/// The name of a row: its label, with the level first for a per-level option.
fn shown_name_in_row(key: &str) -> String {
    let label = descriptor(key).map_or(key, |d| d.label);
    match super::level_of(key) {
        Some(n) => format!(
            "{} \u{b7} {label}",
            super::LEVEL.replace("{n}", &n.to_string())
        ),
        None => label.to_owned(),
    }
}
