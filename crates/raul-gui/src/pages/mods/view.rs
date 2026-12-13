// SPDX-License-Identifier: GPL-3.0-only
//! What the Installed page shows, as plain data: built from the page's state, drawn by `ui.rs`, which answers with
//! [`Event`]s. Nothing here draws, so every rule about what is listed, how it is counted and what it is called is
//! tested without a window.

use super::{
    COMMANDS_DONE, COMMANDS_PART, DETAIL_INSTALLED, DETAIL_MADE, DETAIL_NOTE, DETAIL_OFF,
    DETAIL_PLUGIN_COUNT, DETAIL_PLUGINS, DETAIL_SIZE, DETAIL_STATUS, DETAIL_WHAT,
    DETAIL_WHAT_IT_IS, EMPTY_TITLE, GENERATED_LEGACY, GENERATED_NOTE, GENERATED_OFF, Mods,
    NEEDS_HOVER, STALE_ADVICE, STALE_MAY, STALE_MUST, TAG_ADDON, TAG_ENGINE_PLUGIN, TAG_FILES_ONLY,
    TAG_GAME, TAG_GENERATED, TAG_MISSING, TAG_NEEDS, TAG_OFF, TAG_SEPARATOR, TTW_BUNDLE, TTW_NAME,
    TTW_OFF_WORDS, TTW_SUB, TTW_WHAT, UNLISTED_INFO, UNLISTED_TITLE,
};
use crate::ui::kv::KvItem;
use crate::ui::switch::Checked;
use crate::ui::types::{IconName, Tone};
use raul_ui_model::mod_groups::{self as grouping, Filter, Tri, UNGROUPED};
use raul_ui_model::pages::home::TTW_MOD;
use raul_ui_model::pages::mods::{Generated, ModEntry, Phase, Staleness, Unlisted};
use raul_ui_service::mod_facts::ModFacts;

/// The Fallout 3 DLC Tale of Two Wastelands lists, by name and plugin file.
const TTW_DLC: [(&str, &str); 5] = [
    ("Operation Anchorage", "Anchorage.esm"),
    ("The Pitt", "ThePitt.esm"),
    ("Broken Steel", "BrokenSteel.esm"),
    ("Point Lookout", "PointLookout.esm"),
    ("Mothership Zeta", "Zeta.esm"),
];

/// The two Mods Tale of Two Wastelands always brings with it.
const TTW_LOCKED: [(&str, &str); 2] = [
    ("Fallout 3", "Fallout3.esm"),
    ("TTW core files", "TaleOfTwoWastelands.esm"),
];

/// A tag after a name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TagView {
    /// Its words.
    pub label: String,
    /// Its colour; `None` is neutral.
    pub tone: Option<Tone>,
    /// The icon before the words.
    pub icon: Option<IconName>,
    /// What it says on hover.
    pub hover: Option<String>,
}

impl TagView {
    fn new(label: impl Into<String>, tone: Option<Tone>) -> Self {
        Self {
            label: label.into(),
            tone,
            icon: None,
            hover: None,
        }
    }
}

/// One Mod of the person's groups.
#[allow(clippy::struct_excessive_bools)] // view data: one flag for each thing the part says
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowView {
    /// The folder name.
    pub name: String,
    /// Its place in the list.
    pub place: usize,
    /// The Profile enables it.
    pub on: bool,
    /// Its detail is open.
    pub open: bool,
    /// The page may change it (a switch, a handle, a menu); otherwise the game manages it.
    pub changeable: bool,
    /// The version its folder says.
    pub version: String,
    /// The tags after its name.
    pub tags: Vec<TagView>,
    /// What its detail says.
    pub detail: Vec<KvItem>,
    /// It can move one place up.
    pub up: bool,
    /// It can move one place down.
    pub down: bool,
    /// The group it is in (`Ungrouped` for none).
    pub group: String,
}

/// What the switch of a group says.
#[allow(clippy::struct_excessive_bools)] // view data: one flag for each thing the part says
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupView {
    /// The label of the group.
    pub title: String,
    /// The bucket of Mods without a group: no handle, no menu.
    pub ungrouped: bool,
    /// It is unfolded.
    pub open: bool,
    /// How many of its Mods are on.
    pub x: u64,
    /// How many Mods it holds.
    pub of: u64,
    /// Some are on and some off.
    pub warn: bool,
    /// The group switch; `None` for a group without Mods.
    pub switch: Option<Checked>,
    /// The rows the search and the filter let through.
    pub rows: Vec<RowView>,
    /// What an empty group says.
    pub empty: Option<String>,
    /// It can move one place up.
    pub up: bool,
    /// It can move one place down.
    pub down: bool,
    /// What deleting it does, on hover.
    pub delete_note: String,
}

/// A row of the "Built in" group that is a script extender of the engine.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuiltinRow {
    /// Its name.
    pub name: String,
    /// How many commands it runs.
    pub what: String,
    /// Not every command is there yet.
    pub wip: bool,
}

/// A generated LOD Mod, as a row of the "Built in" group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LodRow {
    /// The folder name.
    pub name: String,
    /// It is on.
    pub on: bool,
    /// Its detail is open.
    pub open: bool,
    /// When it was made, as a time of day.
    pub when: Option<String>,
    /// The tags after its name.
    pub tags: Vec<TagView>,
    /// What its detail says.
    pub detail: Vec<KvItem>,
}

/// The "Built in" group: what the Toolbox brings itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagedView {
    /// It is unfolded.
    pub open: bool,
    /// How many of its rows are on (the engine's are always).
    pub x: u64,
    /// How many rows it holds.
    pub of: u64,
    /// The engine's script extenders.
    pub builtin: Vec<BuiltinRow>,
    /// The generated LOD Mods.
    pub lod: Vec<LodRow>,
}

/// The Tale of Two Wastelands group.
#[allow(clippy::struct_excessive_bools)] // view data: one flag for each thing the part says
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TtwView {
    /// The bundle is installed.
    pub installed: bool,
    /// The group is unfolded.
    pub open: bool,
    /// The bundle is on.
    pub on: bool,
    /// The bundle's row is open.
    pub row_open: bool,
    /// The switch can be turned.
    pub can_toggle: bool,
    /// How many of its rows are on.
    pub x: u64,
    /// How many rows it holds.
    pub of: u64,
    /// The version its folder says.
    pub version: String,
    /// The tags after its name.
    pub tags: Vec<TagView>,
    /// What its detail says.
    pub detail: Vec<KvItem>,
    /// The Fallout 3 DLC: name and plugin file.
    pub parts: Vec<(String, String)>,
    /// The Mods that are always on with it: name and plugin file.
    pub locked: Vec<(String, String)>,
    /// What the second line of the not-installed row says.
    pub sub: String,
}

/// The installed Mods this profile does not list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnlistedView {
    /// What the group is called.
    pub title: String,
    /// What it says under the title.
    pub info: String,
    /// The Mods.
    pub rows: Vec<Unlisted>,
    /// A Mod can be put in the profile now.
    pub can_add: bool,
}

/// What went wrong, as the page says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProblemView {
    /// What did not happen.
    pub what: String,
    /// What it means.
    pub detail: String,
    /// The line that says why.
    pub cause: String,
}

/// The one open dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DialogView {
    /// Delete a Mod, or the generated LOD.
    Remove(crate::pages::parts::confirm::Confirm),
    /// Delete a group.
    Group(crate::pages::parts::confirm::Confirm),
    /// A change that reaches other profiles.
    Others(crate::pages::parts::confirm::Confirm),
    /// The name of a new or renamed group (the text is the page's own).
    Name,
}

/// The page bar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarView {
    /// Whether the setup passed a stability test; `None` while no Mod is on.
    pub stable: Option<bool>,
    /// How many Mods are on.
    pub on: u64,
    /// How many Mods there are.
    pub all: u64,
    /// The one phrase of a page that is not showing its list.
    pub status: Option<String>,
    /// What Undo takes back, for its hover.
    pub undo: Option<String>,
    /// There is an Instance to install into.
    pub can_install: bool,
    /// Installing can start now.
    pub install_ready: bool,
    /// The search.
    pub query: String,
    /// The filter.
    pub filter: Filter,
    /// How many Mods each filter lets through: all, on, off, attention.
    pub counts: [u64; 4],
    /// A change runs.
    pub busy: bool,
}

/// The list of the page.
#[allow(clippy::struct_excessive_bools)] // view data: one flag for each thing the part says
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListView {
    /// The last problem.
    pub problem: Option<ProblemView>,
    /// The "Not tested yet" bar is shown; its flag says a stable version can be gone back to.
    pub snack: Option<bool>,
    /// What an empty profile says.
    pub intro: Option<String>,
    /// The "Built in" group.
    pub managed: Option<ManagedView>,
    /// The Tale of Two Wastelands group.
    pub ttw: Option<TtwView>,
    /// The person's groups.
    pub groups: Vec<GroupView>,
    /// The line of a search and a filter that match nothing.
    pub none: Option<String>,
    /// The search, for the highlight of what it found.
    pub query: String,
    /// A search or a filter is set.
    pub filtered: bool,
    /// A change runs.
    pub busy: bool,
    /// The groups a Mod can be moved to, `Ungrouped` last.
    pub targets: Vec<String>,
    /// The mods not in the profile.
    pub unlisted: Option<UnlistedView>,
    /// The profile has Mods: the page shows the search and New group.
    pub has_mods: bool,
    /// Another change may start.
    pub idle: bool,
}

/// What the body shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BodyView {
    /// No Instance yet: where to set it.
    NoInstance,
    /// The list is being read.
    Reading,
    /// The list.
    List(Box<ListView>),
}

/// Everything the page draws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    /// The bar.
    pub bar: BarView,
    /// The body.
    pub body: BodyView,
    /// The open dialog.
    pub dialog: Option<DialogView>,
}

/// What the person did in the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    /// Install mod… (or its keyboard shortcut).
    Install,
    /// Undo, from the menu of the bar.
    Undo,
    /// An answer of the "Not tested yet" bar.
    Snack(crate::pages::parts::rec_snack::Answer),
    /// The search changed.
    Query(String),
    /// The filter changed.
    Filter(Filter),
    /// Clear filters.
    ClearFilters,
    /// A Mod's row was opened or closed.
    Open(String),
    /// A Mod's switch (the generated LOD's and the bundle's too).
    Toggle(String, bool),
    /// A group was folded or unfolded (the title, or one of the fold keys of the groups the Toolbox keeps).
    Fold(String),
    /// A group switch.
    GroupSwitch(String),
    /// An item of the menu of a group.
    GroupMenu(String, GroupAction),
    /// An item of the menu of a Mod.
    RowMenu(String, RowAction),
    /// Delete… of the generated LOD.
    DeleteGenerated(String),
    /// Regenerate… of the generated LOD.
    Regenerate,
    /// Install… of Tale of Two Wastelands.
    InstallTtw,
    /// A Mod the profile does not list is put in it.
    Adopt(String),
    /// New group.
    NewGroup,
    /// A Mod moved by the keyboard, or dropped on a row: its new place.
    Place(String, usize),
    /// A Mod dropped on a group.
    DropMod(String, String),
    /// A group dropped on another group.
    DropGroup(String, String),
    /// A group moved by the keyboard: `true` up.
    MoveGroup(String, bool),
    /// Settings, from the page that has no Instance.
    OpenSettings,
    /// What the person answered in the open dialog.
    Answer(Answer),
}

/// The answer to a dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// The main button.
    Ok,
    /// Cancel, Escape or a press outside the box.
    Cancel,
}

/// The items of the menu of a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupAction {
    /// Rename…
    Rename,
    /// Move up.
    Up,
    /// Move down.
    Down,
    /// Delete group….
    Delete,
}

/// The items of the menu of a Mod.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RowAction {
    /// Move up.
    Up,
    /// Move down.
    Down,
    /// Move to a group.
    ToGroup(String),
    /// Move to a group made for it, which the name dialog asks for.
    ToNewGroup,
    /// Delete….
    Delete,
}

/// The fold keys of the groups that are not the person's.
pub const MANAGED_FOLD: &str = "\u{1}managed";

fn facts_items(facts: Option<&ModFacts>) -> Vec<KvItem> {
    let Some(f) = facts else {
        return Vec::new();
    };
    let mut items = Vec::new();
    if let Some(note) = &f.note {
        items.push(KvItem::new(DETAIL_NOTE, note.clone()));
    }
    if !f.plugins.is_empty() {
        items.push(KvItem::lines(DETAIL_PLUGINS, f.plugins.clone()).mono(true));
    }
    items.push(KvItem::new(
        DETAIL_SIZE,
        raul_ui_model::pages::mods::size_text(f.size),
    ));
    if let Some(ms) = f.installed_ms {
        items.push(KvItem::new(
            DETAIL_INSTALLED,
            raul_ui_model::pages::mods::date_text(ms),
        ));
    }
    items
}

fn stale_word(stale: Staleness) -> &'static str {
    match stale {
        Staleness::Must => STALE_MUST,
        Staleness::May => STALE_MAY,
    }
}

/// The tags after the name of a Mod: Generated, Made by raul, Separator, Folder missing, Managed by the game, Needs a
/// master, Engine plugin or Files only.
fn mod_tags(
    m: &ModEntry,
    facts: Option<&ModFacts>,
    needs: Option<&(String, String)>,
) -> Vec<TagView> {
    if m.generated.is_some() {
        return vec![TagView::new(TAG_GENERATED, Some(Tone::Acc))];
    }
    if m.addon {
        return vec![TagView::new(TAG_ADDON, Some(Tone::Acc))];
    }
    if m.separator {
        return vec![TagView::new(TAG_SEPARATOR, None)];
    }
    if !m.installed {
        return vec![TagView::new(TAG_MISSING, Some(Tone::Warn))];
    }
    if m.foreign {
        return vec![TagView::new(TAG_GAME, None)];
    }
    if let Some((plugin, master)) = needs {
        let mut tag = TagView::new(TAG_NEEDS.replace("{master}", master), Some(Tone::Err));
        tag.icon = Some(IconName::Err);
        tag.hover = Some(
            NEEDS_HOVER
                .replace("{plugin}", plugin)
                .replace("{master}", master),
        );
        return vec![tag];
    }
    match facts {
        Some(f) if f.engine_plugin && f.plugins.is_empty() => {
            vec![TagView::new(TAG_ENGINE_PLUGIN, None)]
        }
        Some(f) if f.plugins.is_empty() => vec![TagView::new(TAG_FILES_ONLY, None)],
        _ => Vec::new(),
    }
}

fn generated_detail(m: &ModEntry, g: &Generated) -> Vec<KvItem> {
    let mut items = vec![KvItem::new(
        DETAIL_WHAT_IT_IS,
        if g.legacy {
            GENERATED_LEGACY
        } else {
            GENERATED_NOTE
        },
    )];
    if let Some(at) = g.generated_at {
        items.push(KvItem::new(
            DETAIL_MADE,
            raul_ui_model::pages::mods::date_text(at.saturating_mul(1000)),
        ));
    }
    if let Some(stale) = g.stale {
        items.push(KvItem::new(
            DETAIL_STATUS,
            format!("{}. {STALE_ADVICE}", stale_word(stale)),
        ));
    }
    if !m.enabled {
        items.push(KvItem::new(DETAIL_OFF, GENERATED_OFF));
    }
    items
}

impl Mods {
    /// The Mods that need a look, counted for the filter.
    fn attention_count(&self) -> u64 {
        let attention = self.attention();
        self.state
            .mods
            .iter()
            .filter(|m| m.generated.is_none() && attention.contains(&m.name))
            .count() as u64
    }

    /// The bar of the page.
    pub(super) fn current_bar(&self) -> BarView {
        let s = &self.state;
        let listed = s.phase == Phase::Listed;
        let all = s.mod_count() as u64;
        let on = s.enabled_count() as u64;
        BarView {
            stable: (listed && on > 0).then(|| self.known_stable()),
            on,
            all,
            status: match s.phase {
                Phase::NoInstance => Some(super::STATE_NO_INSTANCE.to_owned()),
                Phase::Loading => Some(super::STATE_LOADING.to_owned()),
                Phase::Changing => Some(super::STATE_CHANGING.to_owned()),
                Phase::Listed => None,
            },
            undo: s.undo.clone(),
            can_install: s.instance.is_some(),
            install_ready: self.install.can_open(),
            query: s.query.clone(),
            filter: self.filter,
            counts: [all, on, all - on, self.attention_count()],
            busy: s.busy(),
        }
    }

    /// The person's groups with the rows the search and the filter let through.
    fn group_views(&self) -> Vec<GroupView> {
        let groups = self.groups();
        let last = groups.list().len().saturating_sub(1);
        let owner: std::collections::HashMap<&str, usize> = groups
            .list()
            .iter()
            .enumerate()
            .flat_map(|(i, g)| g.members.iter().map(move |m| (m.as_str(), i)))
            .collect();
        let mut on_in = vec![0_u64; groups.list().len() + 1];
        for m in
            self.state.mods.iter().filter(|m| {
                m.enabled && !m.boundary() && m.name != TTW_MOD && m.generated.is_none()
            })
        {
            on_in[owner
                .get(m.name.as_str())
                .copied()
                .unwrap_or(groups.list().len())] += 1;
        }
        let by_name: std::collections::HashMap<&str, &ModEntry> = self
            .state
            .mods
            .iter()
            .map(|m| (m.name.as_str(), m))
            .collect();
        let sections = self.sections();
        sections
            .into_iter()
            .map(|s| {
                let at = groups.list().iter().position(|g| g.name == s.title);
                let rows = s
                    .rows
                    .iter()
                    .filter_map(|r| by_name.get(r.name.as_str()).copied())
                    .map(|m| {
                        let facts = self.facts.get(&m.name);
                        let needs = self.needs.get(&m.name);
                        let open = self.state.selected.as_deref() == Some(m.name.as_str());
                        RowView {
                            name: m.name.clone(),
                            place: m.position,
                            on: m.enabled,
                            open,
                            changeable: m.changeable(),
                            version: facts.and_then(|f| f.version.clone()).unwrap_or_default(),
                            tags: mod_tags(m, facts, needs),
                            detail: if open { facts_items(facts) } else { Vec::new() },
                            up: self.state.step(&m.name, true).is_some(),
                            down: self.state.step(&m.name, false).is_some(),
                            group: s.title.clone(),
                        }
                    })
                    .collect();
                let members = s.count.parse::<u64>().unwrap_or(0);
                let on = on_in[at.unwrap_or(groups.list().len())];
                GroupView {
                    delete_note: groups.delete_note(&s.title).unwrap_or_default(),
                    title: s.title,
                    ungrouped: s.ungrouped,
                    open: s.open,
                    x: on,
                    of: members,
                    warn: s.toggle == Some(Tri::Mixed),
                    switch: s.toggle.map(|t| match t {
                        Tri::On => Checked::On,
                        Tri::Off => Checked::Off,
                        Tri::Mixed => Checked::Mixed,
                    }),
                    rows,
                    empty: s.empty_text.map(str::to_owned),
                    up: at.is_some_and(|i| i > 0),
                    down: at.is_some_and(|i| i < last),
                }
            })
            .collect()
    }

    /// The "Built in" group: shown while the search and the filter let something of it through.
    fn managed_view(&self) -> Option<ManagedView> {
        let query = self.state.query.trim().to_lowercase();
        let all_or_on = matches!(self.filter, Filter::All | Filter::On);
        let builtin: Vec<BuiltinRow> = if all_or_on {
            self.builtin
                .iter()
                .filter(|b| query.is_empty() || b.name.to_lowercase().contains(&query))
                .map(|b| BuiltinRow {
                    name: b.name.clone(),
                    what: if b.complete() {
                        COMMANDS_DONE.replace("{m}", &b.total.to_string())
                    } else {
                        COMMANDS_PART
                            .replace("{n}", &b.implemented.to_string())
                            .replace("{m}", &b.total.to_string())
                    },
                    wip: !b.complete(),
                })
                .collect()
        } else {
            Vec::new()
        };
        let all_lod: Vec<&ModEntry> = self
            .state
            .mods
            .iter()
            .filter(|m| m.generated.is_some())
            .collect();
        let lod: Vec<LodRow> = all_lod
            .iter()
            .filter(|m| {
                (query.is_empty()
                    || m.name.to_lowercase().contains(&query)
                    || "lod".contains(&query))
                    && match self.filter {
                        Filter::All => true,
                        Filter::On => m.enabled,
                        Filter::Off => !m.enabled,
                        Filter::Attention => {
                            m.generated.as_ref().is_some_and(|g| g.stale.is_some())
                        }
                    }
            })
            .filter_map(|m| {
                let g = m.generated.as_ref()?;
                let mut tags = Vec::new();
                if !m.enabled {
                    tags.push(TagView::new(TAG_OFF, None));
                }
                if let Some(stale) = g.stale {
                    tags.push(TagView::new(stale_word(stale), Some(Tone::Warn)));
                }
                Some(LodRow {
                    name: m.name.clone(),
                    on: m.enabled,
                    open: self.state.selected.as_deref() == Some(m.name.as_str()),
                    when: g
                        .generated_at
                        .map(|at| raul_ui_model::pages::mods::time_text(at.saturating_mul(1000))),
                    tags,
                    detail: generated_detail(m, g),
                })
            })
            .collect();
        if builtin.is_empty() && lod.is_empty() {
            return None;
        }
        let filtered = self.filtering();
        Some(ManagedView {
            open: self.builtin_open || filtered,
            x: self.builtin.len() as u64 + all_lod.iter().filter(|m| m.enabled).count() as u64,
            of: self.builtin.len() as u64 + all_lod.len() as u64,
            builtin,
            lod,
        })
    }

    /// The Tale of Two Wastelands group: it follows the search by its name and the filter by its state.
    fn ttw_view(&self) -> Option<TtwView> {
        let entry = self.state.mods.iter().find(|m| m.name == TTW_MOD);
        let query = self.state.query.trim().to_lowercase();
        if !query.is_empty() && !"tale of two wastelands ttw".contains(&query) {
            return None;
        }
        let fits = match (self.filter, entry) {
            (Filter::All, _) => true,
            (Filter::On, Some(m)) => m.enabled,
            (Filter::Off, Some(m)) => !m.enabled,
            (Filter::Attention, Some(m)) => !m.installed,
            _ => false,
        };
        if !fits {
            return None;
        }
        let open = self.is_open(super::TTW_FOLD) || self.filtering();
        let Some(m) = entry else {
            return Some(TtwView {
                installed: false,
                open,
                on: false,
                row_open: false,
                can_toggle: false,
                x: 0,
                of: 1,
                version: String::new(),
                tags: vec![TagView::new(super::TTW_NOT_INSTALLED, None)],
                detail: Vec::new(),
                parts: Vec::new(),
                locked: Vec::new(),
                sub: TTW_SUB.to_owned(),
            });
        };
        let facts = self.facts.get(TTW_MOD);
        let of = 1 + TTW_DLC.len() + TTW_LOCKED.len();
        let mut tags = Vec::new();
        if !m.installed {
            tags.push(TagView::new(TAG_MISSING, Some(Tone::Warn)));
        }
        let mut bundle = TagView::new(TTW_BUNDLE, None);
        bundle.icon = Some(IconName::Pin);
        tags.push(bundle);
        let mut detail = vec![KvItem::new(DETAIL_WHAT, TTW_WHAT)];
        if let Some(f) = facts {
            if !f.plugins.is_empty() {
                detail.push(KvItem::new(
                    DETAIL_PLUGINS,
                    DETAIL_PLUGIN_COUNT.replace("{n}", &f.plugins.len().to_string()),
                ));
            }
            detail.push(KvItem::new(
                DETAIL_SIZE,
                raul_ui_model::pages::mods::size_text(f.size),
            ));
            if let Some(ms) = f.installed_ms {
                detail.push(KvItem::new(
                    DETAIL_INSTALLED,
                    raul_ui_model::pages::mods::date_text(ms),
                ));
            }
        }
        detail.push(KvItem::new(DETAIL_OFF, TTW_OFF_WORDS));
        Some(TtwView {
            installed: true,
            open,
            on: m.enabled,
            row_open: self.state.selected.as_deref() == Some(TTW_MOD),
            can_toggle: m.installed && !self.state.busy(),
            x: if m.enabled { of as u64 } else { 0 },
            of: of as u64,
            version: facts.and_then(|f| f.version.clone()).unwrap_or_default(),
            tags,
            detail,
            parts: TTW_DLC
                .iter()
                .map(|(n, f)| ((*n).to_owned(), (*f).to_owned()))
                .collect(),
            locked: TTW_LOCKED
                .iter()
                .map(|(n, f)| ((*n).to_owned(), (*f).to_owned()))
                .collect(),
            sub: TTW_NAME.to_owned(),
        })
    }

    /// The installed Mods this profile does not list.
    fn unlisted_view(&self) -> Option<UnlistedView> {
        if self.unlisted.is_empty() {
            return None;
        }
        let profile = self.state.profile.clone().unwrap_or_default();
        Some(UnlistedView {
            title: UNLISTED_TITLE.replace("{profile}", &profile),
            info: UNLISTED_INFO.to_owned(),
            rows: self.unlisted.clone(),
            can_add: !self.state.busy() && matches!(self.stage, super::Stage::Idle),
        })
    }

    /// The problem the page shows, with what it means.
    fn problem_view(&self) -> Option<ProblemView> {
        let p = self.state.problem.as_ref()?;
        let e = super::ERRORS
            .iter()
            .chain(crate::catalogue::SHELL_ERRORS)
            .chain(crate::pages::settings::ERRORS)
            .find(|e| e.id == p.id)
            .copied()
            .unwrap_or(super::LIST_FAILED);
        Some(ProblemView {
            what: e.what.to_owned(),
            detail: e.detail.to_owned(),
            cause: p.cause.clone(),
        })
    }

    /// The body: what the list says in each of its states.
    fn body_view(&self, snack: Option<bool>) -> BodyView {
        let s = &self.state;
        if s.instance.is_none() {
            return BodyView::NoInstance;
        }
        let problem = self.problem_view();
        if s.phase == Phase::Loading && s.mods.is_empty() && problem.is_none() {
            return BodyView::Reading;
        }
        let profile = s.profile.clone().unwrap_or_default();
        let groups = self.groups();
        let mut targets: Vec<String> = groups.list().iter().map(|g| g.name.clone()).collect();
        targets.push(UNGROUPED.to_owned());
        let group_views = if s.mods.is_empty() {
            Vec::new()
        } else {
            self.group_views()
        };
        let none = (self.filtering()
            && group_views.is_empty()
            && self.managed_view().is_none()
            && self.ttw_view().is_none())
        .then(|| grouping::no_match_text(s.query.trim()));
        BodyView::List(Box::new(ListView {
            problem,
            snack,
            intro: s
                .mods
                .is_empty()
                .then(|| EMPTY_TITLE.replace("{profile}", &profile)),
            managed: self.managed_view(),
            ttw: self.ttw_view(),
            groups: group_views,
            none,
            query: s.query.trim().to_owned(),
            filtered: self.filtering(),
            busy: s.busy(),
            targets,
            unlisted: self.unlisted_view(),
            has_mods: !s.mods.is_empty(),
            idle: matches!(self.stage, super::Stage::Idle),
        }))
    }

    /// Everything the page draws.
    pub(super) fn view_data(&self, snack: Option<bool>, dialog: Option<DialogView>) -> View {
        View {
            bar: self.current_bar(),
            body: self.body_view(snack),
            dialog,
        }
    }
}
