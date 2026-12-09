// SPDX-License-Identifier: GPL-3.0-only
//! The changes bar and the View changes dialog (the demo's `.vbar` and `changesDlg`, ADR-0025).
//!
//! A change to a profile only marks it as changed: nothing is a version until the person saves one. The bar says so
//! on every page where changes can be made, and sits to the left of the page's action bar (above it when the window
//! is too narrow). "View changes" opens the dialog, which lists what differs from the current version by section,
//! lets one change be undone, and saves: to the current version, or as a new version with a name. [`Unsaved`] holds
//! the two snapshots and what the dialog shows; the model of what differs is `raul_ui_model::changes`.

use crate::icons::Icon;
use crate::theme::{self, Tokens};
use crate::widgets::{self, ButtonKind, sizes};
use eframe::egui::{self, Color32, RichText};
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
});

/// The width of the bar before it has been drawn once: the room it needs is checked against it.
const BAR_WIDTH_GUESS: f32 = 360.0;
/// The gap between the bar and the action bar beside it (the demo's 10 px).
const GAP: f32 = 10.0;
/// The height of one line of the dialog's sections, and of a section header, for the open-by-default rule.
const LINE_HEIGHT: f32 = 48.0;
const HEADER_HEIGHT: f32 = 54.0;
/// The most a section list grows before it scrolls.
const LIST_MAX_HEIGHT: f32 = 340.0;
/// The dialog's width in its two steps (the demo's `wide` dialog and its plain one), counting its padding.
const LIST_WIDTH: f32 = 760.0;
const NAME_WIDTH: f32 = 520.0;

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
    ToName,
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

/// Draws the changes bar over the page's content: at the bottom, beside the action bar `action` when there is room,
/// above it when there is not, and centred when the page has none. Nothing is drawn when nothing differs.
pub fn bar(
    ui: &mut egui::Ui,
    area: egui::Rect,
    t: &Tokens,
    action: Option<egui::Rect>,
    unsaved: Option<&mut Unsaved>,
    view: View,
) {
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
    let id = egui::Id::unique("changes-bar-width");
    // The bar's width is the one it had last frame: a frame is drawn from its top left corner, so the place it goes
    // is worked out from that width, and corrected on the next frame when the width changes.
    let width = ui
        .ctx()
        .data(|d| d.get_temp::<f32>(id))
        .unwrap_or(BAR_WIDTH_GUESS);
    let height = sizes::ACTION_BAR_HEIGHT;
    let room = |a: egui::Rect| a.left() - GAP - width >= area.left() + crate::layout::ABAR_RIGHT;
    let left_top = match action {
        // Beside the action bar, on its line.
        Some(a) if room(a) => egui::pos2(a.left() - GAP - width, a.top()),
        // Too narrow beside it: right-aligned above it.
        Some(a) => egui::pos2(a.right() - width, a.top() - GAP - height),
        // No action bar: centred in the content, at the bottom.
        None => egui::pos2(
            area.center().x - width / 2.0,
            area.bottom() - crate::layout::ABAR_BOTTOM - height,
        ),
    };
    let frame = egui::Frame::new()
        .fill(t.raise2.color())
        .corner_radius(height / 2.0)
        .inner_margin(egui::Margin {
            left: 18,
            right: 6,
            top: 6,
            bottom: 6,
        })
        .shadow(egui::epaint::Shadow {
            offset: [0, 10],
            blur: 30,
            spread: 0,
            color: Color32::from_black_alpha(128),
        });
    let rect = egui::Rect::from_min_size(left_top, egui::vec2(width, height));
    let response = ui
        .scope_builder(egui::UiBuilder::new().max_rect(rect), |ui| {
            frame
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        // The row is as tall as the button from the start, so the note is centred on the button and
                        // not on the shorter row it would otherwise begin with.
                        ui.set_min_height(sizes::ACTION_BAR_BUTTON);
                        ui.spacing_mut().item_spacing.x = sizes::ACTION_BAR_GAP;
                        ui.label(RichText::new(NOTE).color(t.text.color()));
                        if widgets::bar_button(ui, true, ButtonKind::Primary, None, VIEW).clicked()
                        {
                            u.open_list();
                        }
                        if widgets::snack_close_button(ui).clicked() {
                            u.dismiss();
                        }
                    });
                })
                .response
        })
        .inner;
    let drawn = response.rect.width();
    ui.ctx().data_mut(|d| d.insert_temp(id, drawn));
    if (drawn - width).abs() > 0.5 {
        // The bar was placed with the width of the frame before: draw that frame again, so it sits where it belongs
        // the moment it first shows or the window is resized, not once the person moves the mouse.
        ui.ctx().request_repaint();
    }
}

/// Draws the dialog while it is open, over everything else: the list of changes or the name of a new version.
pub fn dialog(ctx: &egui::Context, t: &Tokens, unsaved: Option<&mut Unsaved>) {
    let Some(u) = unsaved else {
        return;
    };
    let Some(step) = u.step else {
        return;
    };
    let changes = u.changes();
    let width = match step {
        Step::List => LIST_WIDTH,
        Step::Name => NAME_WIDTH,
    };
    let frame = egui::Frame::new()
        .fill(t.raise.color())
        .corner_radius(20)
        .inner_margin(egui::Margin::symmetric(22, 20))
        .shadow(egui::Shadow {
            offset: [0, 12],
            blur: 40,
            spread: 0,
            color: Color32::from_black_alpha(150),
        });
    let mut act = None;
    let response = egui::Modal::new(egui::Id::unique("changes-dialog"))
        .frame(frame)
        .backdrop_color(Color32::from_black_alpha(140))
        .show(ctx, |ui| {
            ui.set_width((width - 44.0).min(ctx.content_rect().width() - 70.0));
            let title = match step {
                Step::List => DIALOG_TITLE.replace("{profile}", &u.profile),
                Step::Name => NAME_TITLE.to_owned(),
            };
            ui.add(
                egui::Label::new(
                    RichText::new(title)
                        .text_style(theme::title_style())
                        .size(theme::base(ctx) * 1.25),
                )
                .wrap(),
            );
            ui.add_space(6.0);
            match step {
                Step::List => list_body(ui, t, u, &changes, &mut act),
                Step::Name => name_body(ui, t, u, &mut act),
            }
        });
    if act.is_none() && response.should_close() {
        act = Some(Act::Close);
    }
    match act {
        None => {}
        Some(Act::Close) => u.step = None,
        Some(Act::Back) => u.step = Some(Step::List),
        Some(Act::ToName) => {
            u.open_name("");
        }
        Some(Act::Fold(kind)) => {
            if let Some(at) = u.folded.iter().position(|k| *k == kind) {
                u.folded.remove(at);
            } else {
                u.folded.push(kind);
            }
        }
        Some(Act::Undo(undo)) => u.undo(&undo),
        Some(Act::Discard) if u.real => u.ask(Request::Discard),
        Some(Act::SaveCurrent) if u.real => u.ask(Request::SaveCurrent),
        Some(Act::Create) if u.real => {
            // The command gets the name as it is meant, without the spaces a field leaves at either end.
            let name = u.version_name.trim().to_owned();
            u.ask(Request::Create(name));
        }
        Some(Act::Discard) => u.discard(),
        Some(Act::SaveCurrent) => u.save_current(),
        Some(Act::Create) => {
            let name = u.version_name.clone();
            // The button is only enabled for a name that is accepted, so a refusal here cannot happen.
            let _ = u.create_version(&name);
        }
    }
}

fn list_body(ui: &mut egui::Ui, t: &Tokens, u: &Unsaved, changes: &Changes, act: &mut Option<Act>) {
    if changes.is_empty() {
        ui.label(RichText::new(NO_CHANGES).color(t.muted.color()));
    } else {
        egui::ScrollArea::vertical()
            .max_height(LIST_MAX_HEIGHT)
            .auto_shrink([false, true])
            .show(ui, |ui| {
                for section in changes.sections() {
                    let open = !u.folded.contains(&section.kind);
                    let title = format!("{} ({})", section.kind.title(), section.lines.len());
                    if widgets::section_header_open(ui, &title, Some(open)).clicked() {
                        *act = Some(Act::Fold(section.kind));
                    }
                    if open {
                        for line in &section.lines {
                            line_row(ui, t, line, act);
                        }
                    }
                    ui.add_space(6.0);
                }
            });
    }
    ui.add_space(12.0);
    widgets::dialog_footer(ui, |ui| {
        if changes.is_empty() {
            if widgets::button(ui, ButtonKind::Primary, CLOSE).clicked() {
                *act = Some(Act::Close);
            }
            return;
        }
        // A Profile with no version yet has nothing to save into or discard back to: only a new version.
        if u.version.is_empty() {
            if widgets::button(ui, ButtonKind::Primary, CREATE_NEW).clicked() {
                *act = Some(Act::ToName);
            }
            return;
        }
        let save = SAVE_TO.replace("{version}", &u.version);
        if widgets::button_icon(ui, ButtonKind::Primary, Some(Icon::Check), &save).clicked() {
            *act = Some(Act::SaveCurrent);
        }
        if widgets::button(ui, ButtonKind::Ghost, CREATE_NEW).clicked() {
            *act = Some(Act::ToName);
        }
        if widgets::button(ui, ButtonKind::Quiet, DISCARD_ALL).clicked() {
            *act = Some(Act::Discard);
        }
    });
}

/// One change: its name, the value before and after at the right, and the undo icon at the far end.
fn line_row(ui: &mut egui::Ui, t: &Tokens, line: &Line, act: &mut Option<Act>) {
    widgets::row_frame(ui, false, |ui| {
        ui.horizontal(|ui| {
            crate::widgets::copyable(ui, RichText::new(&line.name).color(t.text.color()));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                match &line.undo {
                    Some(undo) => {
                        if widgets::icon_button_drawn(ui, Icon::Undo, UNDO_LINE).clicked() {
                            *act = Some(Act::Undo(undo.clone()));
                        }
                    }
                    None => ui.add_space(sizes::ICON_BUTTON),
                }
                ui.label(
                    RichText::new(&line.to)
                        .color(t.text.color())
                        .family(egui::FontFamily::Name(theme::SEMIBOLD.into())),
                );
                if let Some(from) = &line.from {
                    ui.label(RichText::new("→").color(t.muted.color()));
                    crate::widgets::copyable(ui, RichText::new(from).color(t.muted.color()));
                }
            });
        });
    });
}

fn name_body(ui: &mut egui::Ui, t: &Tokens, u: &mut Unsaved, act: &mut Option<Act>) {
    let text = if u.version.is_empty() {
        NAME_TEXT_FIRST.to_owned()
    } else {
        NAME_TEXT.replace("{version}", &u.version)
    };
    ui.add(egui::Label::new(RichText::new(text).color(t.muted.color())).wrap());
    ui.add_space(12.0);
    ui.label(RichText::new(NAME_LABEL).family(egui::FontFamily::Name(theme::SEMIBOLD.into())));
    ui.add_space(4.0);
    let existing: Vec<&str> = u.versions.iter().map(String::as_str).collect();
    let check = validate_name(&u.version_name, &existing, None);
    let input = crate::widgets::TextField::new(&mut u.version_name, "")
        .char_limit(NAME_MAX)
        .show(ui);
    input.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, NAME_LABEL));
    if u.focus_name {
        u.focus_name = false;
        input.request_focus();
    }
    if let Err(NameError::Duplicate) = check {
        ui.add_space(4.0);
        ui.label(RichText::new(DUPLICATE).color(t.err.color()));
    }
    let enter = input.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
    ui.add_space(12.0);
    widgets::dialog_footer(ui, |ui| {
        let accepted = check.is_ok();
        let create = ui.add_enabled_ui(accepted, |ui| {
            widgets::button(ui, ButtonKind::Primary, CREATE)
        });
        if create.inner.clicked() || (enter && accepted) {
            *act = Some(Act::Create);
        }
        if widgets::button(ui, ButtonKind::Quiet, BACK).clicked() {
            *act = Some(Act::Back);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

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
        let mut h = Harness::builder()
            .with_size([900.0, 900.0])
            .with_accessibility_check(false)
            .with_context_setup(crate::set_up)
            .build_ui(move |ui| {
                dialog(ui.ctx(), &crate::theme::DARK, Some(&mut unsaved));
            });
        h.run();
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
        assert!(top - text_bottom < gap, "empty band above the footer");
    }

    #[test]
    fn the_empty_changes_dialog_is_as_tall_as_its_content() {
        let mut u = state();
        u.discard();
        u.open_list();
        assert_footer_fits(u, &[CLOSE], NO_CHANGES, 30.0);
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
        let mut h = Harness::builder()
            .with_size([900.0, 700.0])
            .with_accessibility_check(false)
            .with_context_setup(crate::set_up)
            .build_ui(move |ui| {
                dialog(ui.ctx(), &crate::theme::DARK, Some(&mut unsaved));
            });
        h.run();
        assert!(h.query_by_label(CREATE_NEW).is_some());
        assert!(h.query_all_by_label(DISCARD_ALL).next().is_none());
        assert!(h.query_all_by_label_contains("Save to").next().is_none());
    }

    #[test]
    fn the_name_step_of_a_profile_without_a_version_keeps_none_as_it_was() {
        let mut unsaved = first_version();
        unsaved.open_name("");
        let mut h = Harness::builder()
            .with_size([700.0, 500.0])
            .with_accessibility_check(false)
            .with_context_setup(crate::set_up)
            .build_ui(move |ui| {
                dialog(ui.ctx(), &crate::theme::DARK, Some(&mut unsaved));
            });
        h.run();
        assert!(h.query_by_label(NAME_TEXT_FIRST).is_some());
        let stays = "stays as it was";
        assert!(h.query_all_by_label_contains(stays).next().is_none());
    }

    #[test]
    fn the_name_field_is_the_shared_field_height_and_its_text_is_centred() {
        let mut unsaved = state();
        unsaved.open_name("Without flora");
        let mut h = Harness::builder()
            .with_size([700.0, 500.0])
            .with_accessibility_check(false)
            .with_context_setup(crate::set_up)
            .build_ui(move |ui| {
                dialog(ui.ctx(), &crate::theme::DARK, Some(&mut unsaved));
            });
        h.run();
        let field = h.get_by_role(egui::accesskit::Role::TextInput).rect();
        assert!(
            (field.height() - widgets::FIELD_HEIGHT).abs() < 1.0,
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
        let mut h = Harness::builder()
            .with_size([700.0, 500.0])
            .with_accessibility_check(false)
            .with_context_setup(crate::set_up)
            .build_ui(move |ui| {
                dialog(ui.ctx(), &crate::theme::DARK, Some(&mut drawn.borrow_mut()));
            });
        h.run();
        h.get_by_label(CREATE).click();
        h.run_steps(2);
        assert_eq!(
            kept.borrow_mut().take_requests(),
            vec![Request::Create("Without flora".to_owned())],
            "the spaces around the name are not part of it"
        );
    }

    #[test]
    fn the_bar_is_placed_with_its_own_width_after_the_frame_it_first_shows() {
        use std::cell::Cell;
        use std::rc::Rc;
        let mut unsaved = state();
        let area = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(900.0, 700.0));
        // Building the harness runs frames until nothing asks for another, so the bar is held back until after that:
        // the first step below is then the frame it first shows.
        let shown = Rc::new(Cell::new(false));
        let gate = Rc::clone(&shown);
        let mut h = Harness::builder()
            .with_size([900.0, 700.0])
            .with_accessibility_check(false)
            .with_context_setup(crate::set_up)
            .build_ui(move |ui| {
                bar(
                    ui,
                    area,
                    &crate::theme::DARK,
                    None,
                    gate.get().then_some(&mut unsaved),
                    View::Page(PageId::Lod),
                );
            });
        assert!(
            h.query_by_label(NOTE).is_none(),
            "the bar has not shown yet"
        );
        shown.set(true);
        h.run_steps(1);
        let first = h.get_by_label(NOTE).rect().left();
        h.run_steps(1);
        let second = h.get_by_label(NOTE).rect().left();
        assert!(
            (first - second).abs() > 0.5,
            "the first frame places the bar with the width it guesses ({first} then {second})"
        );
        // The bar's edges are its margins around the note and the button (18 left, 6 right).
        let left = second - 18.0;
        let right = h.get_by_label("\u{d7}").rect().right() + 6.0;
        assert!(
            (f32::midpoint(left, right) - area.center().x).abs() <= 1.0,
            "with no action bar the bar is centred by its own width ({left} to {right})"
        );
        h.run_steps(1);
        let third = h.get_by_label(NOTE).rect().left();
        assert!(
            (second - third).abs() <= 0.5,
            "the bar stays where it belongs once its width is known ({second} then {third})"
        );
        let note = h.get_by_label(NOTE).rect().center().y;
        let button = h.get_by_label(VIEW).rect().center().y;
        assert!(
            (note - button).abs() <= 1.0,
            "the note is centred on the button's height ({note} and {button})"
        );
    }

    /// Draws the bar for `unsaved` in a window and returns the harness.
    fn bar_harness(unsaved: std::rc::Rc<std::cell::RefCell<Unsaved>>) -> Harness<'static> {
        let area = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(900.0, 700.0));
        Harness::builder()
            .with_size([900.0, 700.0])
            .with_accessibility_check(false)
            .with_context_setup(crate::set_up)
            .build_ui(move |ui| {
                bar(
                    ui,
                    area,
                    &crate::theme::DARK,
                    None,
                    Some(&mut unsaved.borrow_mut()),
                    View::Page(PageId::Lod),
                );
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
        h.get_by_label("\u{d7}").click();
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
