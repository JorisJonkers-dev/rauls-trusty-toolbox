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

/// An action of the bar and what it does.
pub type Action = (Do, Act);

/// The main action of the bar and the ones in its menu.
pub type Actions = (Option<Action>, Vec<Action>);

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
    pub main: Option<Action>,
    /// The other actions, in the menu.
    pub rest: Vec<Action>,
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
    pub(super) fn actions(&self) -> Actions {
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
        let pending = self.state.moves();
        let moved = pending.iter().find(|m| m.name == p.name);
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

    pub(super) fn plugins_view(&self) -> PluginsView {
        let s = &self.state;
        if s.current.is_empty() && s.proposed.is_empty() {
            return PluginsView {
                count: 0,
                query: String::new(),
                rows: Vec::new(),
                empty: Some(EMPTY.to_owned()),
            };
        }
        let shown = self.shown();
        let names: Vec<&str> = shown.iter().map(|(_, p)| p.name.as_str()).collect();
        let rows: Vec<RowView> = shown
            .iter()
            .enumerate()
            .map(|(at, (i, p))| self.row_view(at, i + 1, p, &names))
            .collect();
        PluginsView {
            count: rows.len(),
            query: s.query.clone(),
            empty: rows.is_empty().then(|| NO_MATCH.to_owned()),
            rows,
        }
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
                plugins: (!reading).then(|| self.plugins_view()),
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

#[cfg(test)]
mod tests {
    use super::super::{
        CURRENT, ERRORS, INSTANCE, SORT_FAILED, listed, preview, sample, with_full_list,
        with_sections, with_stub,
    };
    use super::*;
    use raul_ui_model::pages::load_order::{Master, Message, Problem, State};

    fn page(state: State) -> LoadOrder {
        LoadOrder::with(State {
            instance: Some(INSTANCE.to_owned()),
            ..state
        })
    }

    fn list(view: &View) -> &ListView {
        match &view.body {
            BodyView::List(list) => list,
            BodyView::NoInstance => panic!("a list was expected"),
        }
    }

    #[test]
    fn a_page_without_an_instance_has_no_list_no_actions_and_no_search() {
        let view = LoadOrder::with(State::default()).current_view(Some(true));
        assert!(matches!(view.body, BodyView::NoInstance));
        assert!(view.bar.main.is_none() && view.bar.rest.is_empty());
        assert!(view.bar.search.is_none());
    }

    #[test]
    fn the_first_read_shows_only_that_it_waits() {
        let loading = page(State {
            phase: Phase::Loading,
            ..State::default()
        });
        let view = loading.current_view(Some(false));
        let list = list(&view);
        let note = list.note.as_ref().expect("the read is announced");
        assert_eq!(
            (note.kind, note.text.as_str(), note.spin),
            (NoticeKind::Acc, READING, true)
        );
        assert!(list.plugins.is_none() && list.locked.is_empty());
        assert_eq!(list.snack, None, "nothing else is offered while it reads");
    }

    #[test]
    fn each_step_that_works_says_what_it_waits_for() {
        let mut s = listed(CURRENT);
        s.sorting();
        let sorting = page(s.clone());
        assert_eq!(sorting.note_view().unwrap().text, SORTING);
        s.previewed(sample(CURRENT), Vec::new());
        s.applying();
        assert_eq!(page(s.clone()).note_view().unwrap().text, STATE_APPLYING);
        s.applied(Some("j".into()));
        let applied = page(s.clone()).note_view().unwrap();
        assert_eq!(
            (applied.kind, applied.text.as_str()),
            (NoticeKind::Ok, APPLIED_NOTE)
        );
        s.undoing();
        assert_eq!(page(s.clone()).note_view().unwrap().text, STATE_UNDOING);
        // A change waits only for a plugin it names.
        s.changing();
        let mut changing = page(s);
        assert!(changing.note_view().is_none());
        changing.target = Some("A.esp".into());
        assert_eq!(changing.note_view().unwrap().text, CHANGING);
    }

    #[test]
    fn a_list_that_loads_a_plugin_before_its_master_says_how_many_places_and_what_sort_does() {
        let mut s = listed(CURRENT);
        s.order_errors = Some(1);
        let note = page(s.clone()).note_view().unwrap();
        assert_eq!(
            (note.kind, note.text.as_str(), note.details.as_deref()),
            (NoticeKind::Warn, UNSORTED_NOTE_ONE, Some(UNSORTED_DETAIL))
        );
        s.order_errors = Some(21);
        assert!(page(s).note_view().unwrap().text.contains("21 places"));
        assert!(page(listed(CURRENT)).note_view().is_none());
        assert!(page(preview()).note_view().is_none());
    }

    #[test]
    fn a_problem_is_told_with_what_it_means_and_what_the_command_said() {
        let mut s = listed(CURRENT);
        s.failed(Problem {
            id: SORT_FAILED.id,
            cause: "the masterlist could not be fetched".to_owned(),
            command: None,
        });
        let view = page(s.clone()).current_view(None);
        let problem = list(&view).problem.as_ref().expect("the problem is shown");
        assert_eq!(problem.what, SORT_FAILED.what);
        assert!(problem.details.starts_with(SORT_FAILED.detail));
        assert!(
            problem
                .details
                .ends_with("the masterlist could not be fetched")
        );
        // A problem the page does not know is shown as a read that failed.
        s.problem = Some(Problem {
            id: "NOT_AN_ERROR",
            cause: "x".to_owned(),
            command: None,
        });
        let view = page(s).current_view(None);
        assert_eq!(list(&view).problem.as_ref().unwrap().what, ERRORS[0].what);
    }

    #[test]
    fn a_preview_lists_its_moves_and_a_sorted_one_says_so() {
        let view = page(preview()).current_view(None);
        let moves = list(&view).moves.as_ref().expect("a preview has moves");
        assert_eq!(moves.title, "The 3 moves");
        assert_eq!(moves.moves.len(), 3);
        assert!(moves.moves.iter().any(|m| m.up && m.tag.starts_with("Up ")));
        assert!(
            moves
                .moves
                .iter()
                .any(|m| !m.up && m.tag.starts_with("Down "))
        );
        let mut s = listed(CURRENT);
        s.sorting();
        s.previewed(sample(CURRENT), Vec::new());
        let view = page(s).current_view(None);
        let moves = list(&view).moves.as_ref().unwrap();
        assert_eq!(
            (moves.title.as_str(), moves.moves.len()),
            (ALREADY_SORTED, 0)
        );
        let view = page(listed(CURRENT)).current_view(None);
        assert!(list(&view).moves.is_none(), "only a preview has moves");
        // One move has its own title.
        let mut s = listed(&["A.esp", "B.esp"]);
        s.sorting();
        s.previewed(sample(&["B.esp"]), Vec::new());
        let view = page(s).current_view(None);
        assert_eq!(list(&view).moves.as_ref().unwrap().title, MOVES_TITLE_ONE);
    }

    #[test]
    fn the_games_plugins_and_ttws_are_locked_sections_numbered_in_the_whole_list() {
        let mut p = page(with_sections());
        p.ttw_open = true;
        let view = p.current_view(None);
        let locked = &list(&view).locked;
        assert_eq!(locked.len(), 2);
        assert_eq!(
            (locked[0].key, locked[0].title, locked[0].open),
            ("base", SECTION_BASE, false)
        );
        assert_eq!(locked[0].count, "3 \u{b7} always on");
        assert_eq!(locked[0].rows[0], (1, "FalloutNV.esm".to_owned()));
        assert_eq!((locked[1].key, locked[1].open), ("ttw", true));
        assert_eq!(locked[1].rows[1], (5, "TaleOfTwoWastelands.esm".to_owned()));
        let view = page(listed(&["SampleRadio.esp"])).current_view(None);
        assert!(list(&view).locked.is_empty(), "no game plugin, no section");
    }

    #[test]
    fn a_row_has_its_number_its_tags_and_what_the_masterlist_and_its_masters_say() {
        let mut state = listed(CURRENT);
        state.current[3].masters = vec![Master {
            name: "Gone.esm".into(),
            present: false,
            active: false,
        }];
        state.current[3].messages = vec![
            Message {
                kind: MessageKind::Note,
                text: "a note".into(),
            },
            Message {
                kind: MessageKind::Error,
                text: "an error".into(),
            },
        ];
        state.current[4].masters = vec![Master {
            name: CURRENT[5].into(),
            present: true,
            active: true,
        }];
        let view = page(state).current_view(None);
        let rows = &list(&view).plugins.as_ref().unwrap().rows;
        let kinds = |i: usize| rows[i].lines.iter().map(|l| l.kind).collect::<Vec<_>>();
        // The row that needs a missing master says so first, then its messages, worst first.
        assert_eq!(rows[3].num, 4);
        assert_eq!(
            kinds(3),
            [StatusKind::Err, StatusKind::Err, StatusKind::Info]
        );
        assert_eq!(
            rows[3].lines[0].text,
            "Needs Gone.esm, which is off or missing"
        );
        assert_eq!(rows[3].lines[1].text, "an error");
        // The row that loads before its master is tagged, and the last one is off.
        assert_eq!(rows[4].tags[0].label, TAG_OUT_OF_ORDER);
        assert_eq!(rows[4].tags[0].tone, Tone::Warn);
        assert!(!rows[rows.len() - 1].on);
        // The first row has no place above it, the last none below.
        assert_eq!(
            (rows[0].step.0.clone(), rows[0].step.1.clone()),
            (None, Some(Place::After(rows[1].name.clone())))
        );
        let last = rows.len() - 1;
        assert_eq!(
            rows[last].step.0,
            Some(Place::Before(rows[last - 1].name.clone()))
        );
        assert_eq!(rows[last].step.1, None);
        assert!(rows.iter().all(|r| r.live && !r.moved));
    }

    #[test]
    fn the_stub_of_a_packed_lod_has_its_tag_and_a_line_that_follows_its_switch() {
        let on = page(with_stub(true)).current_view(None);
        let off = page(with_stub(false)).current_view(None);
        let stub = |v: &View| {
            list(v)
                .plugins
                .as_ref()
                .unwrap()
                .rows
                .last()
                .unwrap()
                .clone()
        };
        let (on, off) = (stub(&on), stub(&off));
        assert_eq!(on.tags[0].label, TAG_GENERATED);
        assert_eq!(
            (on.lines[0].kind, off.lines[0].kind),
            (StatusKind::Info, StatusKind::Warn)
        );
        assert!(off.lines[0].text.contains("is off"));
    }

    #[test]
    fn the_rows_of_a_preview_rest_and_the_moved_ones_carry_their_move() {
        let view = page(preview()).current_view(None);
        let rows = &list(&view).plugins.as_ref().unwrap().rows;
        assert!(
            rows.iter().all(|r| !r.live),
            "a preview cannot be dragged or switched"
        );
        let moved: Vec<&RowView> = rows.iter().filter(|r| r.moved).collect();
        assert_eq!(moved.len(), 3);
        assert!(moved.iter().all(|r| {
            r.tags
                .iter()
                .any(|t| t.tone == Tone::Acc && t.icon.is_some())
        }));
        // A message of the sorter is a line under its plugin.
        assert!(
            rows.iter()
                .any(|r| r.lines.iter().any(|l| l.kind == StatusKind::Warn))
        );
        // While the sorted order is written the rows rest without the accent edge.
        let mut applying = preview();
        applying.applying();
        let view = page(applying).current_view(None);
        assert!(
            list(&view)
                .plugins
                .as_ref()
                .unwrap()
                .rows
                .iter()
                .all(|r| !r.moved)
        );
    }

    #[test]
    fn the_search_and_the_filter_narrow_the_rows_and_the_empty_cases_say_why() {
        let mut p = page(with_full_list());
        let all = list(&p.current_view(None)).plugins.as_ref().unwrap().count;
        p.state.query = "sampleradio".into();
        let view = p.current_view(None);
        let plugins = list(&view).plugins.as_ref().unwrap();
        assert_eq!((plugins.count, plugins.empty.as_deref()), (1, None));
        assert_eq!(plugins.query, "sampleradio");
        p.state.query = "no such plugin".into();
        let view = p.current_view(None);
        assert_eq!(
            list(&view).plugins.as_ref().unwrap().empty.as_deref(),
            Some(NO_MATCH)
        );
        p.state.query.clear();
        p.state.filter = Filter::OutOfOrder;
        let narrowed = list(&p.current_view(None)).plugins.as_ref().unwrap().count;
        assert!(narrowed < all, "{narrowed} of {all}");
        let search = p.current_view(None).bar.search.unwrap();
        assert_eq!(search.second, FILTER_OUT_OF_ORDER);
        assert_eq!(search.counts, [all as u64, narrowed as u64]);
        // A preview narrows by what it moves.
        let mut p = page(preview());
        p.state.filter = Filter::OutOfOrder;
        let moves = list(&p.current_view(None)).plugins.as_ref().unwrap().count;
        assert_eq!(moves, 3);
        assert_eq!(
            p.current_view(None).bar.search.unwrap().second,
            FILTER_MOVED
        );
        // No plugin at all.
        let mut empty = State::default();
        empty.listed("Default".to_owned(), Vec::new());
        let view = page(empty).current_view(None);
        assert_eq!(
            list(&view).plugins.as_ref().unwrap().empty.as_deref(),
            Some(EMPTY)
        );
        assert!(view.bar.search.is_none(), "nothing to search");
    }

    #[test]
    fn the_bar_says_not_tested_yet_only_while_the_banner_shows() {
        let mut p = page(listed(CURRENT));
        assert_eq!(p.current_bar().stable, None);
        p.untested = true;
        assert_eq!(p.current_bar().stable, Some(false));
        assert_eq!(LoadOrder::job_of(Do::Sort), Some(Job::Preview));
        assert_eq!(LoadOrder::job_of(Do::Apply), Some(Job::Apply));
        assert_eq!(LoadOrder::job_of(Do::Undo), Some(Job::Undo));
        assert_eq!(LoadOrder::job_of(Do::Cancel), None);
    }
}
