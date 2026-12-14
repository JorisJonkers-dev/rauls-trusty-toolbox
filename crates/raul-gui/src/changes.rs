// SPDX-License-Identifier: GPL-3.0-only
//! The changes bar and the View changes dialog (the demo's `.vbar` and `changesDlg`, ADR-0025).
//!
//! A change to a profile only marks it as changed: nothing is a version until the person saves one. The bar says so
//! on every page where changes can be made, and sits to the left of the page's action bar (above it when the window
//! is too narrow). "View changes" opens the dialog, which lists what differs from the current version by section,
//! lets one change be undone, and saves: to the current version, or as a new version with a name. [`Unsaved`] holds
//! the two snapshots and what the dialog shows; the model of what differs is `raul_ui_model::changes`.

use crate::icons::Icon;
use crate::ui::action_bar::ActionBar;
use crate::ui::button::{Button, Kind as ButtonKind};
use crate::ui::dialog::{Dialog, Size};
use crate::ui::field::Field;
use crate::ui::grid::Track;
use crate::ui::group::Group as Section;
use crate::ui::row::Row;
use crate::ui::text::{Spacing, Text};
use eframe::egui;
use raul_ui_model::changes::{Changes, Group, Kind, Line, Snapshot, Undo, between};
use raul_ui_model::dialog::{NAME_MAX, NameError, validate_name};
use raul_ui_model::mods::ModRow;
use raul_ui_model::pages::{Flow, PageId, View};

crate::texts!(TEXTS {
    NOTE = "You have unsaved changes";
    VIEW = "View changes";
    DIALOG_TITLE = "Changes to {profile}";
    NO_CHANGES = "No changes left.";
    DISCARD_ALL = "Discard all";
    CREATE_NEW = "Create new version…";
    SAVE_TO = "Save to {version}";
    CLOSE = "Close";
    NAME_TITLE = "Create new version";
    NAME_TEXT = "The current mods and order are kept under this name. {version} stays as it was.";
    NAME_TEXT_FIRST = "The current mods and order are kept under this name.";
    NAME_LABEL = "Name";
    BACK = "Back";
    CREATE = "Create";
    DUPLICATE = "A version with that name exists.";
    UNDO_LINE = "Undo this change";
    BAR_LABEL = "Changes";
    DISCARD = "Discard";
    DISMISS = "Dismiss";
});

/// The height of one line of the dialog's sections, and of a section header, for the open-by-default rule.
const LINE_HEIGHT: f32 = 48.0;
const HEADER_HEIGHT: f32 = 54.0;
/// The most a section list grows before it scrolls.
const LIST_MAX_HEIGHT: f32 = 340.0;
/// The width of the column of a line's change, and of its undo button (`mw: 260px`, `aw: 32px`).
const CHANGE_WIDTH: f32 = 260.0;
const UNDO_WIDTH: f32 = 32.0;

/// The step of the dialog that is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    /// The list of changes.
    List,
    /// The name of a new version.
    Name,
}

/// What the changes bar and its dialog show: the current version, the live profile, and the dialog's state.
/// A change the dialog asks the shell to make with a `raul versions` command, when the Profile's versions are read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// Drop the changes since the current version (`raul versions discard`).
    Discard,
    /// Make the current version the Profile as it is now (`raul versions update`).
    SaveCurrent,
    /// Save the Profile as a new version with this name (`raul versions save`).
    Create(String),
}

/// What the changes bar and its dialog show: the current version, the live profile, and the dialog's state.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Unsaved {
    /// The profile's name, which the dialog's title names.
    pub profile: String,
    /// The name of the current version, which "Save to" names.
    pub version: String,
    /// Every version's name, which a new name is checked against.
    pub versions: Vec<String>,
    /// What the current version holds.
    pub current: Snapshot,
    /// What the profile holds now.
    pub live: Snapshot,
    /// Whether the changes are the Profile's real ones (read from `raul versions`): then Discard, Save and Create
    /// are asked of the Toolbox as [`Request`]s, and a line cannot be undone on its own.
    pub real: bool,
    /// The changes the bar was dismissed for: the bar stays away until the changes differ from these.
    dismissed: Option<String>,
    step: Option<Step>,
    folded: Vec<Kind>,
    version_name: String,
    focus_name: bool,
    requests: Vec<Request>,
}

impl Unsaved {
    /// The state of a profile whose `live` holds changes made after `version` was saved.
    pub fn new(
        profile: impl Into<String>,
        version: impl Into<String>,
        versions: Vec<String>,
        current: Snapshot,
        live: Snapshot,
    ) -> Unsaved {
        Unsaved {
            profile: profile.into(),
            version: version.into(),
            versions,
            current,
            live,
            ..Unsaved::default()
        }
    }

    /// What differs between the current version and the live profile.
    pub fn changes(&self) -> Changes {
        let changes = between(&self.current, &self.live);
        if self.real {
            changes.without_undo()
        } else {
            changes
        }
    }

    /// The changes as one comparable text, to tell whether they are the ones the bar was dismissed for.
    fn fingerprint(&self) -> String {
        format!("{:?}", self.changes().sections())
    }

    /// How many changes are waiting.
    pub fn pending(&self) -> usize {
        self.changes().len()
    }

    /// Puts the bar away until the changes differ from the ones now waiting.
    pub fn dismiss(&mut self) {
        self.dismissed = Some(self.fingerprint());
    }

    /// Whether the bar was dismissed and the changes are still the same.
    pub fn is_dismissed(&self) -> bool {
        self.dismissed
            .as_ref()
            .is_some_and(|d| *d == self.fingerprint())
    }

    /// `new`, which the Profile was read as, keeping the dismissal of `old` so that reading the Profile again does
    /// not bring a dismissed bar back.
    pub fn keep_dismissal(mut new: Option<Unsaved>, old: Option<&Unsaved>) -> Option<Unsaved> {
        if let (Some(n), Some(o)) = (new.as_mut(), old) {
            n.dismissed.clone_from(&o.dismissed);
        }
        new
    }

    /// Takes the changes the dialog asked for, to be made with `raul versions`.
    pub fn take_requests(&mut self) -> Vec<Request> {
        std::mem::take(&mut self.requests)
    }

    /// Whether the dialog asked for something the shell has not started yet.
    pub fn has_requests(&self) -> bool {
        !self.requests.is_empty()
    }

    /// Whether the dialog is open.
    pub fn dialog_open(&self) -> bool {
        self.step.is_some()
    }

    /// Opens the list of changes. The sections that do not fit are folded shut, as the demo folds them: all of them
    /// when the list is long, and every one after the first two.
    pub fn open_list(&mut self) {
        let changes = self.changes();
        let estimate: f32 = changes
            .sections()
            .iter()
            .map(|s| {
                HEADER_HEIGHT
                    + LINE_HEIGHT * f32::from(u16::try_from(s.lines.len()).unwrap_or(u16::MAX))
            })
            .sum();
        self.folded = if estimate <= LIST_MAX_HEIGHT {
            Vec::new()
        } else {
            changes.sections().iter().skip(2).map(|s| s.kind).collect()
        };
        self.step = Some(Step::List);
    }

    /// Opens the name step of "Create new version" with `typed` in its field.
    pub fn open_name(&mut self, typed: &str) {
        self.step = Some(Step::Name);
        typed.clone_into(&mut self.version_name);
        self.focus_name = true;
    }

    /// Takes one change back in the live profile, as the dialog's undo icon does.
    pub fn undo(&mut self, undo: &Undo) {
        self.live.undo(&self.current, undo);
    }

    /// Asks for `request` to be made with `raul versions`, and closes the dialog: the bar goes when the change ran
    /// and the Profile is read again.
    fn ask(&mut self, request: Request) {
        self.requests.push(request);
        self.step = None;
    }

    /// Discards every change: the live profile becomes the current version again.
    pub fn discard(&mut self) {
        self.live = self.current.clone();
        self.step = None;
    }

    /// Saves the changes into the current version, which keeps its name.
    pub fn save_current(&mut self) {
        self.current = self.live.clone();
        self.step = None;
    }

    /// Saves the changes as a new version with `name`, which becomes the current one. The name is checked like a
    /// profile name: it is trimmed, may not be empty, and may not match another version's name.
    ///
    /// # Errors
    /// The [`NameError`] the name breaks; nothing changes then.
    pub fn create_version(&mut self, name: &str) -> Result<(), NameError> {
        let existing: Vec<&str> = self.versions.iter().map(String::as_str).collect();
        let name = validate_name(name, &existing, None)?;
        self.versions.push(name.clone());
        self.version = name;
        self.current = self.live.clone();
        self.step = None;
        Ok(())
    }
}

/// What the person did in the dialog this frame, applied once the frame is drawn.
enum Act {
    Close,
    Back,
    ToList,
    ToName,
    Dismiss,
    Fold(Kind),
    Undo(Undo),
    Discard,
    SaveCurrent,
    Create,
}

/// The sample the pictures and the fixtures show (docs/design/screenshots 152 to 154): the profile "Mine", whose
/// current version is "First version", with "Wasteland Flora Overhaul" switched on and Tale of Two Wastelands
/// enabled since then.
pub fn sample() -> Unsaved {
    let row = |enabled| ModRow {
        name: "Wasteland Flora Overhaul".to_owned(),
        enabled,
    };
    let groups = vec![Group {
        id: "ug".to_owned(),
        name: "Ungrouped".to_owned(),
    }];
    let current = Snapshot {
        mods: vec![row(false)],
        groups: groups.clone(),
        membership: Vec::new(),
        plugins: Vec::new(),
        tale: false,
        lod: Vec::new(),
    };
    let live = Snapshot {
        mods: vec![row(true)],
        groups,
        membership: Vec::new(),
        plugins: Vec::new(),
        tale: true,
        lod: Vec::new(),
    };
    Unsaved::new(
        "Mine",
        "First version",
        vec!["First version".to_owned()],
        current,
        live,
    )
}

/// Draws the changes bar over the page's content (`UiActionBar` with a note, the demo's profile changes bar): at the
/// bottom right, with Discard, View changes and the dismiss button. Nothing is drawn when nothing differs.
pub fn bar(ui: &mut egui::Ui, unsaved: Option<&mut Unsaved>, view: View) {
    // Not on System (the Versions page here) or Doctor, nor during setup (versions.feature, US-VERS-16).
    if matches!(
        view,
        View::Page(PageId::Versions | PageId::Doctor) | View::Flow(Flow::Setup)
    ) {
        return;
    }
    let Some(u) = unsaved else {
        return;
    };
    if u.changes().is_empty() || u.is_dismissed() {
        return;
    }
    let mut act = None;
    ActionBar::new(BAR_LABEL).note(NOTE).show(ui, |ui| {
        if Button::new()
            .kind(ButtonKind::Ghost)
            .label(DISCARD)
            .show(ui)
            .clicked()
        {
            act = Some(Act::Discard);
        }
        if Button::new()
            .kind(ButtonKind::Primary)
            .label(VIEW)
            .show(ui)
            .clicked()
        {
            act = Some(Act::ToList);
        }
        if Button::new()
            .kind(ButtonKind::Ghost)
            .icon(Icon::X)
            .title(DISMISS)
            .show(ui)
            .clicked()
        {
            act = Some(Act::Dismiss);
        }
    });
    if let Some(act) = act {
        apply(u, act);
    }
}

/// Does what the person asked for in the bar or the dialog.
fn apply(u: &mut Unsaved, act: Act) {
    match act {
        Act::Close => u.step = None,
        Act::Back => u.step = Some(Step::List),
        Act::ToList => u.open_list(),
        Act::ToName => {
            u.open_name("");
        }
        Act::Dismiss => u.dismiss(),
        Act::Fold(kind) => {
            if let Some(at) = u.folded.iter().position(|k| *k == kind) {
                u.folded.remove(at);
            } else {
                u.folded.push(kind);
            }
        }
        Act::Undo(undo) => u.undo(&undo),
        Act::Discard if u.real => u.ask(Request::Discard),
        Act::SaveCurrent if u.real => u.ask(Request::SaveCurrent),
        Act::Create if u.real => {
            // The command gets the name as it is meant, without the spaces a field leaves at either end.
            let name = u.version_name.trim().to_owned();
            u.ask(Request::Create(name));
        }
        Act::Discard => u.discard(),
        Act::SaveCurrent => u.save_current(),
        Act::Create => {
            let name = u.version_name.clone();
            // The button is only enabled for a name that is accepted, so a refusal here cannot happen.
            let _ = u.create_version(&name);
        }
    }
}

/// Draws the dialog while it is open, over everything else (`ChangesDialog`): the list of changes or the name of a
/// new version.
pub fn dialog(ui: &mut egui::Ui, unsaved: Option<&mut Unsaved>) {
    let Some(u) = unsaved else {
        return;
    };
    let Some(step) = u.step else {
        return;
    };
    let mut act = None;
    let closed = match step {
        Step::List => list_dialog(ui, u, &mut act),
        Step::Name => name_dialog(ui, u, &mut act),
    };
    if act.is_none() && closed {
        act = Some(Act::Close);
    }
    if let Some(act) = act {
        apply(u, act);
    }
}

/// The list of changes with its choices. Returns whether the scrim or Escape closed it.
fn list_dialog(ui: &mut egui::Ui, u: &Unsaved, act: &mut Option<Act>) -> bool {
    let changes = u.changes();
    let title = DIALOG_TITLE.replace("{profile}", &u.profile);
    let ok = Dialog::id_of(&title).with("ok");
    let pressed = std::cell::Cell::new(None);
    let out = Dialog::new(title)
        .size(Size::Wide)
        .actions(|ui| {
            let button = |ui: &mut egui::Ui, kind, label: String, icon: Option<Icon>| {
                let mut b = Button::new().kind(kind).label(label);
                if let Some(icon) = icon {
                    b = b.icon(icon);
                }
                b.show(ui).clicked()
            };
            if changes.is_empty() {
                if Button::new()
                    .kind(ButtonKind::Primary)
                    .label(CLOSE)
                    .k(ok)
                    .show(ui)
                    .clicked()
                {
                    pressed.set(Some(Act::Close));
                }
                return;
            }
            // A Profile with no version yet has nothing to save into or discard back to: only a new version.
            if u.version.is_empty() {
                if button(ui, ButtonKind::Primary, CREATE_NEW.to_owned(), None) {
                    pressed.set(Some(Act::ToName));
                }
                return;
            }
            if button(ui, ButtonKind::Ghost, DISCARD_ALL.to_owned(), None) {
                pressed.set(Some(Act::Discard));
            }
            if button(ui, ButtonKind::Sec, CREATE_NEW.to_owned(), None) {
                pressed.set(Some(Act::ToName));
            }
            let save = SAVE_TO.replace("{version}", &u.version);
            if button(ui, ButtonKind::Primary, save, Some(Icon::Check)) {
                pressed.set(Some(Act::SaveCurrent));
            }
        })
        .show(ui, |ui| {
            if changes.is_empty() {
                Text::new()
                    .text(NO_CHANGES)
                    .spacing(Spacing::Block)
                    .show(ui);
                return;
            }
            for section in changes.sections() {
                let mut open = !u.folded.contains(&section.kind);
                let title = format!("{} ({})", section.kind.title(), section.lines.len());
                let group = Section::new(title).open(&mut open).show(ui, |ui| {
                    for line in &section.lines {
                        if let Some(undo) = line_row(ui, line) {
                            pressed.set(Some(Act::Undo(undo)));
                        }
                    }
                });
                if group.response.changed() {
                    pressed.set(Some(Act::Fold(section.kind)));
                }
            }
        });
    if let Some(p) = pressed.take() {
        *act = Some(p);
    }
    out.close
}

/// One change: its name, the value before and after at the right, and the undo button at the far end. Returns the
/// undo when that button was pressed.
fn line_row(ui: &mut egui::Ui, line: &Line) -> Option<Undo> {
    let said = match &line.from {
        Some(from) => format!("{from} \u{2192} {}", line.to),
        None => line.to.clone(),
    };
    let mut undone = None;
    Row::new()
        .name(line.name.clone())
        .meta([said])
        .mw([Track::Px(CHANGE_WIDTH)])
        .acts(true)
        .aw(Track::Px(UNDO_WIDTH))
        .acts_slot(|ui| {
            if let Some(undo) = &line.undo
                && Button::new()
                    .kind(ButtonKind::Ghost)
                    .icon(Icon::Undo)
                    .title(UNDO_LINE)
                    .show(ui)
                    .clicked()
            {
                undone = Some(undo.clone());
            }
        })
        .show(ui);
    undone
}

/// The name of a new version. Returns whether the scrim or Escape closed it.
fn name_dialog(ui: &mut egui::Ui, u: &mut Unsaved, act: &mut Option<Act>) -> bool {
    let text = if u.version.is_empty() {
        NAME_TEXT_FIRST.to_owned()
    } else {
        NAME_TEXT.replace("{version}", &u.version)
    };
    let existing: Vec<String> = u.versions.clone();
    let existing: Vec<&str> = existing.iter().map(String::as_str).collect();
    let check = validate_name(&u.version_name, &existing, None);
    let accepted = check.is_ok();
    let id = Dialog::id_of(NAME_TITLE).with("name");
    let pressed = std::cell::Cell::new(None);
    let focus = std::mem::take(&mut u.focus_name);
    let out = Dialog::new(NAME_TITLE)
        .actions(|ui| {
            if Button::new()
                .kind(ButtonKind::Ghost)
                .label(BACK)
                .show(ui)
                .clicked()
            {
                pressed.set(Some(Act::Back));
            }
            if Button::new()
                .kind(ButtonKind::Primary)
                .label(CREATE)
                .dis(!accepted)
                .k(id.with("ok"))
                .show(ui)
                .clicked()
            {
                pressed.set(Some(Act::Create));
            }
        })
        .show(ui, |ui| {
            Text::new().text(text).spacing(Spacing::Block).show(ui);
            let mut field = Field::new(id, &mut u.version_name, NAME_LABEL).max(NAME_MAX);
            if let Err(NameError::Duplicate) = check {
                field = field.error(DUPLICATE);
            }
            let input = field.show(ui);
            if focus {
                input.response.request_focus();
            }
            if input.enter && accepted {
                pressed.set(Some(Act::Create));
            }
        });
    if let Some(p) = pressed.take() {
        *act = Some(p);
    }
    out.close
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    /// A harness that draws `add` in a window `size` big.
    fn window<'a>(size: [f32; 2], add: impl FnMut(&mut egui::Ui) + 'a) -> Harness<'a> {
        Harness::builder()
            .with_size(size)
            .with_accessibility_check(false)
            .with_context_setup(crate::set_up)
            .build_ui(add)
    }

    fn row(name: &str, enabled: bool) -> ModRow {
        ModRow {
            name: name.to_owned(),
            enabled,
        }
    }

    fn state() -> Unsaved {
        let current = Snapshot {
            mods: vec![row("Wasteland Flora Overhaul", false)],
            ..Snapshot::default()
        };
        let mut live = current.clone();
        live.mods[0].enabled = true;
        live.tale = true;
        Unsaved::new(
            "Mine",
            "First version",
            vec!["First version".to_owned()],
            current,
            live,
        )
    }

    #[test]
    fn the_bar_follows_the_changes() {
        let mut u = state();
        assert!(!u.changes().is_empty());
        u.discard();
        assert!(u.changes().is_empty());
        assert!(!u.dialog_open());
    }

    #[test]
    fn opening_the_list_sets_the_step_and_folds_nothing_when_short() {
        let mut u = state();
        u.open_list();
        assert!(u.dialog_open());
        assert_eq!(u.folded, Vec::<Kind>::new());
    }

    #[test]
    fn a_long_list_folds_every_section_after_the_second() {
        let mut u = state();
        let mut live = u.live.clone();
        live.mods = (0..12).map(|i| row(&format!("Mod {i}"), true)).collect();
        live.lod = vec![("Quality".to_owned(), "High".to_owned())];
        u.current.lod = vec![("Quality".to_owned(), "Low".to_owned())];
        u.live = live;
        u.open_list();
        let sections = u.changes().sections().len();
        assert!(sections > 2);
        assert_eq!(u.folded.len(), sections - 2);
    }

    #[test]
    fn undo_takes_one_change_back_and_discard_all_takes_the_rest() {
        let mut u = state();
        u.undo(&Undo::Tale);
        assert_eq!(u.changes().len(), 1);
        u.discard();
        assert!(u.changes().is_empty());
    }

    #[test]
    fn save_to_the_current_version_keeps_its_name_and_count() {
        let mut u = state();
        u.save_current();
        assert!(u.changes().is_empty());
        assert_eq!(u.version, "First version");
        assert_eq!(u.versions.len(), 1);
    }

    #[test]
    fn a_new_version_takes_a_free_name_and_becomes_current() {
        let mut u = state();
        assert_eq!(u.create_version("  "), Err(NameError::Empty));
        assert_eq!(u.create_version("first VERSION"), Err(NameError::Duplicate));
        assert!(!u.changes().is_empty());
        assert_eq!(u.create_version(" Without flora "), Ok(()));
        assert_eq!(u.version, "Without flora");
        assert_eq!(u.versions, ["First version", "Without flora"]);
        assert!(u.changes().is_empty());
    }

    /// A Profile with no version yet that holds one enabled mod.
    fn first_version() -> Unsaved {
        let live = Snapshot {
            mods: vec![row("Wasteland Flora Overhaul", true)],
            ..Snapshot::default()
        };
        Unsaved::new("Mine", "", Vec::new(), Snapshot::default(), live)
    }

    /// Draws the dialog in a tall window and checks that its footer ends at the frame's bottom inset, packs to the
    /// right inset, and leaves no empty band above it.
    fn assert_footer_fits(mut unsaved: Unsaved, buttons: &[&str], last_text: &str, gap: f32) {
        let mut h = window([900.0, 900.0], move |ui| {
            dialog(ui, Some(&mut unsaved));
        });
        h.run_steps(8);
        let frame = crate::dialog::modal_rect(&h.ctx);
        let rects: Vec<egui::Rect> = buttons.iter().map(|b| h.get_by_label(b).rect()).collect();
        let bottom = rects.iter().map(egui::Rect::bottom).fold(0.0, f32::max);
        assert!((frame.bottom() - 20.0 - bottom).abs() < 1.5, "bottom inset");
        let right = rects.iter().map(egui::Rect::right).fold(0.0, f32::max);
        assert!((frame.right() - 22.0 - right).abs() < 1.5, "right inset");
        assert!(
            rects.windows(2).all(|w| w[0].right() >= w[1].right()),
            "the primary button is the rightmost"
        );
        let text_bottom = h
            .query_all_by_label_contains(last_text)
            .map(|n| n.rect().bottom())
            .fold(0.0, f32::max);
        let top = rects.iter().map(egui::Rect::top).fold(f32::MAX, f32::min);
        assert!(
            top - text_bottom < gap,
            "empty band above the footer: {}",
            top - text_bottom
        );
    }

    #[test]
    fn the_empty_changes_dialog_is_as_tall_as_its_content() {
        let mut u = state();
        u.discard();
        u.open_list();
        // The shared dialog keeps 40 points between the last line and its buttons (the demo's gap), not more.
        assert_footer_fits(u, &[CLOSE], NO_CHANGES, 40.5);
    }

    #[test]
    fn the_name_step_sits_on_its_footer() {
        let mut u = state();
        u.open_name("");
        // The label, 4 px, the 40 px field and 12 px of space come before the footer.
        assert_footer_fits(u, &[CREATE, BACK], NAME_LABEL, 70.0);
    }

    #[test]
    fn a_profile_without_a_version_offers_only_a_new_one() {
        let mut unsaved = first_version();
        unsaved.open_list();
        let mut h = window([900.0, 700.0], move |ui| {
            dialog(ui, Some(&mut unsaved));
        });
        h.run_steps(8);
        assert!(h.query_by_label(CREATE_NEW).is_some());
        assert!(h.query_all_by_label(DISCARD_ALL).next().is_none());
        assert!(h.query_all_by_label_contains("Save to").next().is_none());
    }

    #[test]
    fn the_name_step_of_a_profile_without_a_version_keeps_none_as_it_was() {
        let mut unsaved = first_version();
        unsaved.open_name("");
        let mut h = window([700.0, 500.0], move |ui| {
            dialog(ui, Some(&mut unsaved));
        });
        h.run_steps(8);
        assert!(h.query_by_label(NAME_TEXT_FIRST).is_some());
        let stays = "stays as it was";
        assert!(h.query_all_by_label_contains(stays).next().is_none());
    }

    #[test]
    fn the_name_field_is_the_shared_field_height() {
        let mut unsaved = state();
        unsaved.open_name("Without flora");
        let mut h = window([700.0, 500.0], move |ui| {
            dialog(ui, Some(&mut unsaved));
        });
        h.run_steps(8);
        let fill = crate::ui::tokens::Colors::of(crate::theme::Display::default()).raise2;
        let field = crate::ui::testing::rects(&h)
            .into_iter()
            .find(|r| r.fill == fill)
            .expect("the field is painted")
            .rect;
        assert!(
            (field.height() - crate::ui::field::HEIGHT).abs() < 1.0,
            "the field is {} high",
            field.height()
        );
    }

    #[test]
    fn a_version_created_from_the_dialog_is_asked_for_by_its_trimmed_name() {
        use std::cell::RefCell;
        use std::rc::Rc;
        let mut unsaved = state();
        // The Profile's own versions are read from `raul versions`, so the dialog asks the shell for the change.
        unsaved.real = true;
        unsaved.open_name("  Without flora  ");
        let kept = Rc::new(RefCell::new(unsaved));
        let drawn = Rc::clone(&kept);
        let mut h = window([700.0, 500.0], move |ui| {
            dialog(ui, Some(&mut drawn.borrow_mut()));
        });
        h.run_steps(8);
        h.get_by_label(CREATE).click();
        h.run_steps(2);
        assert_eq!(
            kept.borrow_mut().take_requests(),
            vec![Request::Create("Without flora".to_owned())],
            "the spaces around the name are not part of it"
        );
    }

    #[test]
    fn the_bar_sits_at_the_bottom_right_once_its_width_is_known() {
        use std::cell::Cell;
        use std::rc::Rc;
        let mut unsaved = state();
        // Building the harness runs frames until nothing asks for another, so the bar is held back until after that:
        // the next frames are the ones it first shows in.
        let shown = Rc::new(Cell::new(false));
        let gate = Rc::clone(&shown);
        let mut h = window([900.0, 700.0], move |ui| {
            bar(
                ui,
                gate.get().then_some(&mut unsaved),
                View::Page(PageId::Lod),
            );
        });
        assert!(
            h.query_by_label(NOTE).is_none(),
            "the bar has not shown yet"
        );
        shown.set(true);
        h.run_steps(4);
        let settled = h.get_by_label(NOTE).rect().left();
        h.run_steps(2);
        assert!(
            (settled - h.get_by_label(NOTE).rect().left()).abs() <= 0.5,
            "the bar stays where it belongs once its width is known"
        );
        let dismiss = h.get_by_label(DISMISS).rect();
        let room = 900.0 - dismiss.right();
        assert!(
            (crate::ui::action_bar::RIGHT..crate::ui::action_bar::RIGHT + 24.0).contains(&room),
            "the bar ends at the page's right edge less its margin: {room}"
        );
        let note = h.get_by_label(NOTE).rect().center().y;
        let button = h.get_by_label(VIEW).rect().center().y;
        assert!(
            (note - button).abs() <= 1.0,
            "the note is centred on the button's height ({note} and {button})"
        );
        assert!(h.query_by_label(DISCARD).is_some(), "Discard is on the bar");
    }

    #[test]
    fn discard_on_the_bar_takes_the_changes_back_and_view_changes_opens_the_list() {
        use std::cell::RefCell;
        use std::rc::Rc;
        let kept = Rc::new(RefCell::new(state()));
        let mut h = bar_harness(Rc::clone(&kept));
        h.run_steps(4);
        h.get_by_label(VIEW).click();
        h.run_steps(2);
        assert!(kept.borrow().dialog_open());
        kept.borrow_mut().step = None;
        h.run_steps(2);
        h.get_by_label(DISCARD).click();
        h.run_steps(2);
        assert!(kept.borrow().changes().is_empty());
    }

    /// Draws the bar for `unsaved` in a window and returns the harness.
    fn bar_harness(unsaved: std::rc::Rc<std::cell::RefCell<Unsaved>>) -> Harness<'static> {
        window([900.0, 700.0], move |ui| {
            bar(ui, Some(&mut unsaved.borrow_mut()), View::Page(PageId::Lod));
        })
    }

    #[test]
    fn the_cross_hides_the_bar_until_the_changes_differ() {
        use std::cell::RefCell;
        use std::rc::Rc;
        let kept = Rc::new(RefCell::new(state()));
        let mut h = bar_harness(Rc::clone(&kept));
        h.run_steps(3);
        assert!(h.query_by_label(NOTE).is_some());
        h.get_by_label(DISMISS).click();
        h.run_steps(3);
        assert!(h.query_by_label(NOTE).is_none(), "the bar is put away");
        // Reading the Profile again with the same changes keeps it away.
        let again = Unsaved::keep_dismissal(Some(state()), Some(&kept.borrow()));
        *kept.borrow_mut() = again.expect("a state");
        h.run_steps(3);
        assert!(h.query_by_label(NOTE).is_none());
        // A further change brings it back.
        kept.borrow_mut().live.mods.push(row("Another mod", true));
        h.run_steps(3);
        assert!(h.query_by_label(NOTE).is_some(), "a new change shows it");
    }

    #[test]
    fn saving_or_discarding_clears_the_dismissal() {
        let mut u = state();
        u.dismiss();
        assert!(u.is_dismissed());
        u.discard();
        assert!(!u.is_dismissed(), "nothing is dismissed without changes");
        u.live.tale = true;
        assert!(!u.is_dismissed(), "the changes are new ones");
    }

    /// A profile whose version holds an enabled mod and a disabled one, with nothing changed.
    fn kept() -> Unsaved {
        let current = Snapshot {
            mods: vec![row("On", true), row("Off", false)],
            ..Snapshot::default()
        };
        Unsaved::new(
            "Mine",
            "First",
            vec!["First".to_owned()],
            current.clone(),
            current,
        )
    }

    #[test]
    fn installing_a_mod_that_is_off_shows_no_bar_and_enabling_it_does() {
        use std::cell::RefCell;
        use std::rc::Rc;
        let kept = Rc::new(RefCell::new(kept()));
        let mut h = bar_harness(Rc::clone(&kept));
        kept.borrow_mut().live.mods.push(row("New", false));
        h.run_steps(3);
        assert_eq!(kept.borrow().pending(), 0);
        assert!(
            h.query_by_label(NOTE).is_none(),
            "a new mod is not a change"
        );
        kept.borrow_mut().live.mods[2].enabled = true;
        h.run_steps(3);
        assert!(kept.borrow().pending() > 0);
        assert!(h.query_by_label(NOTE).is_some(), "enabling it is");
    }

    #[test]
    fn deleting_an_enabled_mod_is_a_change_and_a_disabled_one_is_not() {
        let mut off = kept();
        off.live.mods.retain(|m| m.name != "Off");
        assert_eq!(off.pending(), 0);
        let mut on = kept();
        on.live.mods.retain(|m| m.name != "On");
        assert_eq!(on.pending(), 1);
    }
}
