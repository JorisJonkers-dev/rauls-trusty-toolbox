// SPDX-License-Identifier: GPL-3.0-only
//! What the Load order page shows, as plain data: built once a frame from the page's state (no drawing, so each part
//! is tested on its own) and drawn by `ui.rs`. What the person does comes back as an [`Event`].

use super::{
    ALREADY_SORTED, ALWAYS_ON, APPLIED_NOTE, APPLY, APPLY_ONE, CANCEL, CHANGING, EMPTY,
    FILTER_MOVED, FILTER_OUT_OF_ORDER, GENERATED_NOTE, GENERATED_OFF, Job, LoadOrder, MASTERS,
    MOVES_TITLE, MOVES_TITLE_ONE, NEEDS, NO_MATCH, NOTHING_TO_MOVE, READING, SECTION_BASE,
    SECTION_TTW, SORT, SORTING, STATE_APPLYING, STATE_IN_ORDER, STATE_SORTED, STATE_UNDOING,
    STATE_UNTESTED, TAG_DOWN, TAG_GENERATED, TAG_OUT_OF_ORDER, TAG_UP, UNDO, UNSORTED_DETAIL,
    UNSORTED_NOTE, UNSORTED_NOTE_ONE, found, is_generated_lod, state_text,
};
use crate::pages::parts::{page_acts::Act, rec_snack};
use crate::ui::notice::Kind as NoticeKind;
use crate::ui::status::Kind as StatusKind;
use crate::ui::types::{IconName, Tone};
use raul_ui_model::pages::load_order::{
    Filter, MessageKind, Phase, Place, Plugin, Section, section_of,
};

/// What the bar's actions do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Do {
    /// Sort: the preview of the moves.
    Sort,
    /// Apply the moves of the preview.
    Apply,
    /// Leave the preview.
    Cancel,
    /// Undo the last change of the list.
    Undo,
}

/// What the person did in the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// A bar action.
    Do(Do),
    /// The search text changed.
    Query(String),
    /// The filter changed.
    Filter(Filter),
    /// A locked section's header was pressed: its key (`base` or `ttw`).
    Fold(&'static str),
    /// A plugin's switch was flipped to this.
    Toggle(String, bool),
    /// A plugin was moved to this place.
    Place(String, Place),
    /// An answer of the untested-setup bar.
    Snack(rec_snack::Answer),
    /// The Settings button of the page without an Instance.
    OpenSettings,
}

/// The bar: title chips, the state line, the actions, the search and the filter.
#[derive(Debug, Clone)]
pub struct BarView {
    /// `Some(false)` while the setup is untested.
    pub stable: Option<bool>,
    /// The counts, or the plain state line.
    pub counts: String,
    /// The states after the counts.
    pub statuses: Vec<(StatusKind, String)>,
    /// The main button.
    pub main: Option<(Do, Act)>,
    /// The other actions, in the menu.
    pub rest: Vec<(Do, Act)>,
    /// The search and the filter; none while there is no list.
    pub search: Option<SearchView>,
}

/// The search and the filter of the bar.
#[derive(Debug, Clone)]
pub struct SearchView {
    /// The search text.
    pub query: String,
    /// The filter chosen.
    pub filter: Filter,
    /// The label of the second choice and the counts of both: `All n` and `Out of order n` (`Moved n`).
    pub second: &'static str,
    /// How many plugins the list has, and how many the second choice leaves.
    pub counts: [u64; 2],
}

/// The page without a body of rows, or with it.
#[derive(Debug, Clone)]
pub enum BodyView {
    /// There is no Instance.
    NoInstance,
    /// The page's rows and notes.
    List(Box<ListView>),
}

/// A line the page says above its rows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoteView {
    /// What the line means.
    pub kind: NoticeKind,
    /// The words.
    pub text: String,
    /// The plain detail behind the Details link.
    pub details: Option<String>,
    /// Work that goes on: the line turns.
    pub spin: bool,
}

/// The problem the page shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProblemView {
    /// What went wrong.
    pub what: String,
    /// The plain detail, then what the command said.
    pub details: String,
}

/// One move of the preview.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoveView {
    /// The plugin.
    pub name: String,
    /// The tag: "Up 2".
    pub tag: String,
    /// Up or down.
    pub up: bool,
}

/// The preview's group of moves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovesView {
    /// Its title.
    pub title: String,
    /// The moves.
    pub moves: Vec<MoveView>,
}

/// A section of the game's own plugins, which cannot be moved or turned off.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LockedView {
    /// Its fold key.
    pub key: &'static str,
    /// Its title.
    pub title: &'static str,
    /// The count and "always on".
    pub count: String,
    /// It is unfolded.
    pub open: bool,
    /// Its rows: the number and the name.
    pub rows: Vec<(usize, String)>,
}

/// A tag of a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagView {
    /// Its words.
    pub label: String,
    /// Its tone.
    pub tone: Tone,
    /// Its icon.
    pub icon: Option<IconName>,
}

/// A line under a row's name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineView {
    /// What it means.
    pub kind: StatusKind,
    /// The words.
    pub text: String,
}

/// One plugin's row.
#[derive(Debug, Clone)]
pub struct RowView {
    /// The file name.
    pub name: String,
    /// Its place in the whole list.
    pub num: usize,
    /// It is on.
    pub on: bool,
    /// The group and the masters it needs.
    pub sub: Option<String>,
    /// Its tags.
    pub tags: Vec<TagView>,
    /// Its notes: what it needs, what the masterlist says.
    pub lines: Vec<LineView>,
    /// The sort moves it: the row has an accent edge.
    pub moved: bool,
    /// The row can be moved and its switch used.
    pub live: bool,
    /// Where Alt+Up puts it, and Alt+Down.
    pub step: (Option<Place>, Option<Place>),
}

/// The "Your plugins" group.
#[derive(Debug, Clone)]
pub struct PluginsView {
    /// How many rows it lists.
    pub count: usize,
    /// The search text, whose match is marked.
    pub query: String,
    /// The rows.
    pub rows: Vec<RowView>,
    /// What an empty list says.
    pub empty: Option<String>,
}

/// The body of a list.
#[derive(Debug, Clone)]
pub struct ListView {
    /// The last problem.
    pub problem: Option<ProblemView>,
    /// What the page waits for, or tells about the order.
    pub note: Option<NoteView>,
    /// The preview's moves.
    pub moves: Option<MovesView>,
    /// The "Not tested yet" bar is shown; its flag says a stable version can be gone back to.
    pub snack: Option<bool>,
    /// The game's and TTW's plugins.
    pub locked: Vec<LockedView>,
    /// The person's plugins; none while the first read waits.
    pub plugins: Option<PluginsView>,
}

/// The whole page of a frame.
#[derive(Debug, Clone)]
pub struct View {
    /// The bar.
    pub bar: BarView,
    /// The body.
    pub body: BodyView,
}

fn move_tag(m: &raul_ui_model::pages::load_order::Move) -> MoveView {
    let n = m.from.abs_diff(m.to).to_string();
    MoveView {
        name: m.name.clone(),
        tag: if m.up() { TAG_UP } else { TAG_DOWN }.replace("{n}", &n),
        up: m.up(),
    }
}

impl LoadOrder {
    /// Whether the plugins can be moved and switched: the list rests.
    pub(super) fn at_rest(&self) -> bool {
        matches!(self.state.phase, Phase::Listed | Phase::Applied)
    }

    /// Whether the rows are the preview's.
    pub(super) fn previewing(&self) -> bool {
        matches!(self.state.phase, Phase::Preview | Phase::Applying)
    }

    /// The plugins of the person's section, as the filter and the search let them through.
    pub(super) fn shown(&self) -> Vec<(usize, &Plugin)> {
        let preview = self.previewing();
        let order = if preview {
            &self.state.proposed
        } else {
            &self.state.current
        };
        let out_of_order = self.state.out_of_order();
        let moves = self.state.moves();
        order
            .iter()
            .enumerate()
            .filter(|(_, p)| section_of(&p.name) == Section::Mods)
            .filter(|(_, p)| {
                if preview {
                    found(&self.state, p)
                        && (self.state.filter == Filter::All
                            || moves.iter().any(|m| m.name == p.name))
                } else {
                    self.state.matches(p, &out_of_order)
                }
            })
            .collect()
    }

    /// The bar's actions: the main button and the menu.
    pub(super) fn actions(&self) -> (Option<(Do, Act)>, Vec<(Do, Act)>) {
        if self.state.instance.is_none() {
            return (None, Vec::new());
        }
        match self.state.phase {
            Phase::Preview => {
                let n = self.state.moves().len();
                let label = match n {
                    0 => NOTHING_TO_MOVE.to_owned(),
                    1 => APPLY_ONE.to_owned(),
                    n => APPLY.replace("{n}", &n.to_string()),
                };
                (
                    Some((
                        Do::Apply,
                        Act::new(label).title(super::APPLY_HOVER).dis(n == 0),
                    )),
                    vec![(Do::Cancel, Act::new(CANCEL))],
                )
            }
            Phase::Listed | Phase::Applied => {
                let sort = Act::new(SORT)
                    .icon(IconName::Load)
                    .title(super::SORT_HOVER)
                    .dis(self.state.current.is_empty());
                let mut rest = Vec::new();
                if self.state.journal.is_some() {
                    rest.push((
                        Do::Undo,
                        Act::new(UNDO).icon(IconName::Undo).title(super::UNDO_HOVER),
                    ));
                }
                (Some((Do::Sort, sort)), rest)
            }
            _ => (None, Vec::new()),
        }
    }

    /// The counts and the states of the bar's line.
    pub(super) fn counts(&self) -> (String, Vec<(StatusKind, String)>) {
        let s = &self.state;
        let mut statuses = Vec::new();
        let counts = match s.phase {
            Phase::Listed | Phase::Applied if !s.current.is_empty() => {
                let missing: usize = s.current.iter().map(|p| p.needs().len()).sum();
                let ooo = s.out_of_order().len();
                if missing > 0 {
                    statuses.push((
                        StatusKind::Err,
                        match missing {
                            1 => super::MISSING_MASTER_ONE.to_owned(),
                            n => super::MISSING_MASTERS.replace("{n}", &n.to_string()),
                        },
                    ));
                } else if ooo > 0 {
                    statuses.push((
                        StatusKind::Warn,
                        super::OUT_OF_ORDER_COUNT.replace("{n}", &ooo.to_string()),
                    ));
                } else if s.unsorted().is_none() {
                    // As the demo: a list with nothing out of order says so, so Sort is not taken for a needed step.
                    statuses.push((StatusKind::Ok, STATE_IN_ORDER.to_owned()));
                }
                super::COUNTS
                    .replace("{n}", &s.current.len().to_string())
                    .replace("{a}", &s.active().to_string())
            }
            Phase::Preview => {
                let moves = match s.moves().len() {
                    0 => STATE_SORTED.to_owned(),
                    1 => super::PREVIEW_ONE.to_owned(),
                    n => super::PREVIEW.replace("{n}", &n.to_string()),
                };
                super::PREVIEW_COUNTS
                    .replace("{n}", &s.proposed.len().to_string())
                    .replace("{moves}", &moves)
            }
            _ => state_text(s),
        };
        if self.untested && !matches!(s.phase, Phase::NoInstance) {
            let listed = matches!(s.phase, Phase::Listed | Phase::Applied | Phase::Preview)
                && !s.current.is_empty();
            if listed {
                statuses.push((StatusKind::Warn, STATE_UNTESTED.to_owned()));
            }
        }
        (counts, statuses)
    }

    /// The bar of the page.
    pub(super) fn current_bar(&self) -> BarView {
        let s = &self.state;
        let (counts, statuses) = self.counts();
        let (main, rest) = self.actions();
        let preview = self.previewing();
        let listed = if preview { &s.proposed } else { &s.current };
        let total = listed
            .iter()
            .filter(|p| section_of(&p.name) == Section::Mods)
            .count() as u64;
        let (second, left) = if preview {
            (
                FILTER_MOVED,
                s.moves()
                    .iter()
                    .filter(|m| section_of(&m.name) == Section::Mods)
                    .count() as u64,
            )
        } else {
            let ooo = s.out_of_order();
            (
                FILTER_OUT_OF_ORDER,
                ooo.iter()
                    .filter(|n| section_of(n) == Section::Mods)
                    .count() as u64,
            )
        };
        let has_rows = !s.current.is_empty() || !s.proposed.is_empty();
        BarView {
            stable: self.untested_shown().then_some(false),
            counts,
            statuses,
            main,
            rest,
            search: (s.instance.is_some() && has_rows).then(|| SearchView {
                query: s.query.clone(),
                filter: s.filter,
                second,
                counts: [total, left],
            }),
        }
    }

    /// The note under the bar for the step the page is in: what it waits for, or what it says about the order.
    pub(super) fn note_view(&self) -> Option<NoteView> {
        let s = &self.state;
        let wait = |text: &str| NoteView {
            kind: NoticeKind::Acc,
            text: text.to_owned(),
            details: None,
            spin: true,
        };
        match s.phase {
            Phase::Loading if s.current.is_empty() && s.problem.is_none() => Some(wait(READING)),
            Phase::Sorting => Some(wait(SORTING)),
            Phase::Applying => Some(wait(STATE_APPLYING)),
            Phase::Undoing => Some(wait(STATE_UNDOING)),
            Phase::Changing => self.target.is_some().then(|| wait(CHANGING)),
            Phase::Applied => Some(NoteView {
                kind: NoticeKind::Ok,
                text: APPLIED_NOTE.to_owned(),
                details: None,
                spin: false,
            }),
            Phase::Listed => s.unsorted().map(|n| NoteView {
                kind: NoticeKind::Warn,
                text: match n {
                    1 => UNSORTED_NOTE_ONE.to_owned(),
                    n => UNSORTED_NOTE.replace("{n}", &n.to_string()),
                },
                details: Some(UNSORTED_DETAIL.to_owned()),
                spin: false,
            }),
            _ => None,
        }
    }

    pub(super) fn problem_view(&self) -> Option<ProblemView> {
        let p = self.state.problem.as_ref()?;
        let e = super::ERRORS
            .iter()
            .chain(crate::catalogue::SHELL_ERRORS)
            .chain(crate::pages::settings::ERRORS)
            .find(|e| e.id == p.id)
            .copied()
            .unwrap_or(super::LIST_FAILED);
        let said = crate::pages::settings::without_command_hints(&p.cause);
        Some(ProblemView {
            what: e.what.to_owned(),
            details: format!("{}\n{said}", e.detail),
        })
    }

    pub(super) fn moves_view(&self) -> Option<MovesView> {
        if self.state.phase != Phase::Preview {
            return None;
        }
        let moves = self.state.moves();
        Some(MovesView {
            title: match moves.len() {
                0 => ALREADY_SORTED.to_owned(),
                1 => MOVES_TITLE_ONE.to_owned(),
                n => MOVES_TITLE.replace("{n}", &n.to_string()),
            },
            moves: moves.iter().map(move_tag).collect(),
        })
    }

    pub(super) fn locked_view(
        &self,
        key: &'static str,
        title: &'static str,
        which: Section,
    ) -> Option<LockedView> {
        let preview = self.previewing();
        let order = if preview {
            &self.state.proposed
        } else {
            &self.state.current
        };
        let rows: Vec<(usize, String)> = order
            .iter()
            .enumerate()
            .filter(|(_, p)| section_of(&p.name) == which)
            .map(|(i, p)| (i + 1, p.name.clone()))
            .collect();
        (!rows.is_empty()).then(|| LockedView {
            key,
            title,
            count: ALWAYS_ON.replace("{n}", &rows.len().to_string()),
            open: if which == Section::Base {
                self.base_open
            } else {
                self.ttw_open
            },
            rows,
        })
    }

    /// The row of a plugin: `at` is its place among the rows shown, `names` the names shown.
    pub(super) fn row_view(&self, at: usize, num: usize, p: &Plugin, names: &[&str]) -> RowView {
        let preview = self.previewing();
        let moves = self.state.moves();
        let moved = moves.iter().find(|m| m.name == p.name);
        let misordered = !preview && self.state.out_of_order().contains(&p.name);
        let live = self.at_rest();
        let mut tags = Vec::new();
        let generated = is_generated_lod(&p.name);
        if generated {
            tags.push(TagView {
                label: TAG_GENERATED.to_owned(),
                tone: Tone::Info,
                icon: None,
            });
        }
        if let Some(m) = moved {
            let v = move_tag(m);
            tags.push(TagView {
                label: v.tag,
                tone: Tone::Acc,
                icon: Some(if v.up { IconName::Up } else { IconName::Down }),
            });
        } else if misordered {
            tags.push(TagView {
                label: TAG_OUT_OF_ORDER.to_owned(),
                tone: Tone::Warn,
                icon: None,
            });
        }
        let masters: Vec<&str> = p.masters.iter().map(|m| m.name.as_str()).collect();
        let needs = (!masters.is_empty()).then(|| MASTERS.replace("{names}", &masters.join(", ")));
        let sub = match (&p.group, needs) {
            (Some(g), Some(n)) => Some(format!("{g} \u{b7} {n}")),
            (Some(g), None) => Some(g.clone()),
            (None, n) => n,
        };
        let mut lines = Vec::new();
        if generated {
            lines.push(if p.active {
                LineView {
                    kind: StatusKind::Info,
                    text: GENERATED_NOTE.replace("{name}", &p.name),
                }
            } else {
                LineView {
                    kind: StatusKind::Warn,
                    text: GENERATED_OFF.replace("{name}", &p.name),
                }
            });
        }
        lines.extend(p.needs().into_iter().map(|need| LineView {
            kind: StatusKind::Err,
            text: NEEDS.replace("{name}", need),
        }));
        let mut ordered: Vec<_> = p.messages.iter().collect();
        ordered.sort_by_key(|m| std::cmp::Reverse(m.kind));
        lines.extend(ordered.into_iter().map(|m| LineView {
            kind: match m.kind {
                MessageKind::Error => StatusKind::Err,
                MessageKind::Warning => StatusKind::Warn,
                MessageKind::Note => StatusKind::Info,
            },
            text: m.text.clone(),
        }));
        let step = (
            (at > 0).then(|| Place::Before(names[at - 1].to_owned())),
            names.get(at + 1).map(|n| Place::After((*n).to_owned())),
        );
        RowView {
            name: p.name.clone(),
            num,
            on: p.active,
            sub,
            tags,
            lines,
            moved: moved.is_some() && self.state.phase == Phase::Preview,
            live,
            step,
        }
    }

    pub(super) fn plugins_view(&self) -> Option<PluginsView> {
        let s = &self.state;
        if s.current.is_empty() && s.proposed.is_empty() {
            return Some(PluginsView {
                count: 0,
                query: String::new(),
                rows: Vec::new(),
                empty: Some(EMPTY.to_owned()),
            });
        }
        let shown = self.shown();
        let names: Vec<&str> = shown.iter().map(|(_, p)| p.name.as_str()).collect();
        let rows: Vec<RowView> = shown
            .iter()
            .enumerate()
            .map(|(at, (i, p))| self.row_view(at, i + 1, p, &names))
            .collect();
        Some(PluginsView {
            count: rows.len(),
            query: s.query.clone(),
            empty: rows.is_empty().then(|| NO_MATCH.to_owned()),
            rows,
        })
    }

    /// The page of this frame.
    pub(super) fn current_view(&self, snack: Option<bool>) -> View {
        let s = &self.state;
        let body = if s.instance.is_none() {
            BodyView::NoInstance
        } else {
            let reading = s.phase == Phase::Loading && s.current.is_empty() && s.problem.is_none();
            BodyView::List(Box::new(ListView {
                problem: self.problem_view(),
                note: self.note_view(),
                moves: self.moves_view(),
                snack: if reading { None } else { snack },
                locked: if reading {
                    Vec::new()
                } else {
                    [
                        self.locked_view("base", SECTION_BASE, Section::Base),
                        self.locked_view("ttw", SECTION_TTW, Section::Ttw),
                    ]
                    .into_iter()
                    .flatten()
                    .collect()
                },
                plugins: if reading { None } else { self.plugins_view() },
            }))
        };
        View {
            bar: self.current_bar(),
            body,
        }
    }

    /// What a bar action starts.
    pub(super) fn job_of(act: Do) -> Option<Job> {
        match act {
            Do::Sort => Some(Job::Preview),
            Do::Apply => Some(Job::Apply),
            Do::Undo => Some(Job::Undo),
            Do::Cancel => None,
        }
    }
}
