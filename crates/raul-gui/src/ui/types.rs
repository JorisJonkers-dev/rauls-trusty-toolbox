// SPDX-License-Identifier: GPL-3.0-only
//! The port of `types.ts`: the prop types several components share. An icon is named by [`IconName`], the icon set
//! of [`crate::icons`], where the demo passes a key of `icons.ts`.

use super::tokens::Colors;
use eframe::egui::Color32;
use std::collections::BTreeMap;

pub use crate::icons::Icon as IconName;

/// The colour of a meaning: what the demo passes as `tone` (`'ok' | 'warn' | 'err' | 'info' | 'acc' | 'muted'`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Tone {
    /// Done, found, good.
    Ok,
    /// A warning.
    Warn,
    /// A failure.
    Err,
    /// Neutral information.
    Info,
    /// The accent.
    Acc,
    /// Quiet.
    Muted,
}

impl Tone {
    /// The text colour of the tone. Info is neutral, not blue: it reads as muted text.
    pub fn color(self, c: &Colors) -> Color32 {
        match self {
            Tone::Ok => c.ok,
            Tone::Warn => c.warn,
            Tone::Err => c.err,
            Tone::Acc => c.accent,
            Tone::Info | Tone::Muted => c.muted,
        }
    }
}

/// How bad an attention dot is (`sev`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Sev {
    /// A warning: amber.
    Warn,
    /// A problem: red.
    Err,
}

/// One item of a job (`JobItem`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct JobItem {
    /// Its name.
    pub name: String,
    /// A quiet word after the name.
    pub meta: Option<String>,
}

/// One line of a menu (`MenuItem`): a heading, a separator or an item. The demo's `act`, `arg` and `run` are not
/// here: the owner of the menu acts on the pick it gets back.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MenuItem {
    /// A heading line; the other fields are unused then.
    pub head: Option<String>,
    /// A separator line; the other fields are unused then.
    pub sep: bool,
    /// The item's text.
    pub label: Option<String>,
    /// The icon before the text.
    pub icon: Option<IconName>,
    /// Disabled.
    pub dis: bool,
    /// A radio item (or an option of a list): whether it is the chosen one. `None` is a plain item.
    pub cur: Option<bool>,
    /// The delete item: red.
    pub danger: bool,
    /// A quiet word at the right edge (a shortcut).
    pub note: Option<String>,
    /// The tooltip.
    pub title: Option<String>,
    /// A second line under the label.
    pub sub: Option<String>,
    /// A chip after the label.
    pub chip: Option<String>,
    /// What the owner of the menu maps a pick back to.
    pub id: Option<String>,
}

impl MenuItem {
    /// An item with `label`.
    pub fn item(label: impl Into<String>) -> Self {
        Self {
            label: Some(label.into()),
            ..Self::default()
        }
    }

    /// A heading.
    pub fn head(text: impl Into<String>) -> Self {
        Self {
            head: Some(text.into()),
            ..Self::default()
        }
    }

    /// A separator.
    pub fn sep() -> Self {
        Self {
            sep: true,
            ..Self::default()
        }
    }

    /// With an icon before the text.
    #[must_use]
    pub fn icon(mut self, icon: IconName) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Disabled or not.
    #[must_use]
    pub fn dis(mut self, dis: bool) -> Self {
        self.dis = dis;
        self
    }

    /// A radio item, chosen or not.
    #[must_use]
    pub fn cur(mut self, cur: bool) -> Self {
        self.cur = Some(cur);
        self
    }

    /// The delete item or not.
    #[must_use]
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    /// With a quiet word at the right edge.
    #[must_use]
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    /// With a tooltip.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// With a second line under the label.
    #[must_use]
    pub fn sub(mut self, sub: impl Into<String>) -> Self {
        self.sub = Some(sub.into());
        self
    }

    /// With a chip after the label.
    #[must_use]
    pub fn chip(mut self, chip: impl Into<String>) -> Self {
        self.chip = Some(chip.into());
        self
    }

    /// With the id the owner maps a pick back to.
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Whether this line can be picked: not a heading and not a separator.
    pub fn is_item(&self) -> bool {
        self.head.is_none() && !self.sep
    }
}

/// The attention dot of a navigation item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavDot {
    /// How bad it is.
    pub sev: Sev,
    /// Why it is there.
    pub why: String,
}

/// One item of the sidebar (`NavItem`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavItem {
    /// What the page maps a press back to.
    pub id: String,
    /// Its text.
    pub label: String,
    /// Its icon.
    pub icon: IconName,
    /// The open page.
    pub on: bool,
    /// A job of this page is running.
    pub busy: bool,
    /// The attention dot.
    pub dot: Option<NavDot>,
}

/// A headed group of sidebar items (`NavGroup`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavGroup {
    /// The heading.
    pub head: String,
    /// The items.
    pub items: Vec<NavItem>,
}

/// The kind of one segment of a bar: its colour.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SegKind {
    /// Done well: green.
    Ok,
    /// `done`: drawn as [`SegKind::Ok`].
    Done,
    /// Ready, in: the accent.
    Ready,
    /// By hand: amber.
    Hand,
    /// A hitch: amber.
    Hitch,
    /// `skip`: drawn as [`SegKind::Hitch`].
    Skip,
    /// Failed: red.
    Fail,
    /// Already there: the info colour.
    There,
    /// Here but not in yet: muted.
    Got,
    /// Missing: not counted in the bar's value.
    Miss,
}

/// One segment of a bar (`BarSeg`): its kind, its size in the bar's total, and a label for the tooltip.
#[derive(Debug, Clone, PartialEq)]
pub struct BarSeg {
    /// Its kind.
    pub kind: SegKind,
    /// Its size in the bar's total.
    pub size: f32,
    /// What the tooltip calls it.
    pub label: Option<String>,
}

impl BarSeg {
    /// A segment of `kind` and `size` without a label.
    pub fn new(kind: SegKind, size: f32) -> Self {
        Self {
            kind,
            size,
            label: None,
        }
    }

    /// With a label for the tooltip.
    #[must_use]
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }
}

/// One count under a time bar: `[icon, count, label, cls]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeCount {
    /// Its icon.
    pub icon: IconName,
    /// The count.
    pub count: u64,
    /// What is counted.
    pub label: String,
    /// The tone of the count, if it has one.
    pub tone: Option<Tone>,
}

/// The time bar of a job (`TimeBar`): the caller writes the texts.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TimeBar {
    /// The line over the bar.
    pub label: Option<String>,
    /// The segments of the bar.
    pub segs: Option<Vec<BarSeg>>,
    /// The bar's total.
    pub total: Option<f32>,
    /// The share done, 0 to 100, when there are no segments.
    pub pct: Option<f32>,
    /// The text under the left end.
    pub left: Option<String>,
    /// The text under the middle.
    pub centre: Option<String>,
    /// The text under the right end.
    pub right: Option<String>,
    /// The counts under the bar.
    pub counts: Vec<TimeCount>,
    /// Some parts are not counted.
    pub incomplete: bool,
    /// Not knowing how long.
    pub ind: bool,
    /// What the warn segment counts in the legend (default skipped); empty leaves it out.
    pub skip_label: Option<String>,
}

/// One choice of a drop-down (`SelectOpt`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SelectOpt {
    /// Its text.
    pub t: String,
    /// A chip after it.
    pub chip: Option<String>,
    /// A detail line under it.
    pub d: Option<String>,
    /// The heading of its group.
    pub g: Option<String>,
}

/// The direction a list is sorted in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum SortDir {
    /// Ascending.
    #[default]
    Asc,
    /// Descending.
    Desc,
}

/// The state of a filtered list (`ListState`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListState {
    /// The search text.
    pub q: String,
    /// The filter chip.
    pub f: String,
    /// The drop-down filters, by name.
    pub x: BTreeMap<String, String>,
    /// The sorted column.
    pub s: String,
    /// The direction.
    pub d: SortDir,
}

/// A row of the search-or-go-to box (`PaletteItem`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteItem {
    /// Its icon.
    pub icon: IconName,
    /// Its text.
    pub label: String,
    /// What it is.
    pub kind: String,
}

/// A stat tile (`StatTile`): label, value, the tone of the value (or of its icon) and the icon.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatTile {
    /// What is counted.
    pub label: String,
    /// The value, as text.
    pub value: String,
    /// The tone of the value.
    pub tone: Option<Tone>,
    /// The icon.
    pub icon: Option<IconName>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;

    #[test]
    fn a_tone_is_its_token_and_info_is_neutral() {
        let c = Colors::of(theme::Display::default());
        assert_eq!(Tone::Ok.color(&c), c.ok);
        assert_eq!(Tone::Warn.color(&c), c.warn);
        assert_eq!(Tone::Err.color(&c), c.err);
        assert_eq!(Tone::Acc.color(&c), c.accent);
        assert_eq!(Tone::Info.color(&c), c.muted);
        assert_eq!(Tone::Muted.color(&c), c.muted);
    }

    #[test]
    fn menu_lines_and_bar_segments_build_up() {
        let item = MenuItem::item("Rename")
            .icon(IconName::Edit)
            .dis(true)
            .cur(false)
            .danger(true)
            .note("F2")
            .title("Rename the profile")
            .sub("Default")
            .chip("2")
            .id("rename");
        assert!(item.is_item() && item.dis && item.danger);
        assert_eq!(item.cur, Some(false));
        assert_eq!(item.label.as_deref(), Some("Rename"));
        assert_eq!(
            (
                item.note.as_deref(),
                item.sub.as_deref(),
                item.chip.as_deref()
            ),
            (Some("F2"), Some("Default"), Some("2"))
        );
        assert_eq!(item.id.as_deref(), Some("rename"));
        assert_eq!(item.title.as_deref(), Some("Rename the profile"));
        assert_eq!(item.icon, Some(IconName::Edit));
        assert!(!MenuItem::head("Profiles").is_item());
        assert!(!MenuItem::sep().is_item());
        let seg = BarSeg::new(SegKind::Ok, 4.0).label("Installed");
        assert_eq!(seg.label.as_deref(), Some("Installed"));
        assert_eq!(seg.kind, SegKind::Ok);
        assert_eq!(SortDir::default(), SortDir::Asc);
    }
}
