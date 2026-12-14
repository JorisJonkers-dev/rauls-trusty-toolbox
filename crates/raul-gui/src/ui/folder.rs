// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiFolder.vue`: THE folder. It shows, finds and edits one folder, the same everywhere (Setup,
//! Settings, System). The path sits in the standard field and is typed in directly (Enter or leaving the field
//! commits it). Inside the field: the state icon on the left; on the right Find (looks on the drives), the folder
//! (opens the picker) and open (shows it in the file manager). `space`: the folder's drive as one bar, used already
//! (accent), needed here (amber), free (green), and what is needed, drawn as one block with the bar and
//! "142 GB free on D" under it.
//!
//! The typed text is kept between frames under the field's id and follows `path` whenever the page changes it.

use super::bar::Bar;
use super::button::{Button, Kind as ButtonKind};
use super::context::{self, Place};
use super::field::Field;
use super::state;
use super::status::{Kind as StatusKind, Status};
use super::text::Text;
use super::tokens::{self, Colors};
use super::types::{BarSeg, IconName, SegKind};
use eframe::egui::{self, Color32, Stroke};

crate::texts!(TEXTS {
    FIND = "Look for it on the drives";
    BROWSE = "Browse for the folder";
    OPEN = "Open the folder in the file manager";
    USED_ALREADY = "Used already";
    NEEDED_HERE = "Needed here";
    FREE = "Free";
});

/// `state`: how the folder is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum State {
    /// The folder is right.
    Ok,
    /// It works, with a warning.
    Warn,
    /// It is wrong: `why` is drawn as the field's error.
    Err,
    /// It is being looked for.
    Run,
    /// Nothing is known yet.
    Off,
}

impl State {
    /// The status drawn at the start of the field.
    pub fn status(self) -> StatusKind {
        match self {
            State::Ok => StatusKind::Ok,
            State::Warn => StatusKind::Warn,
            State::Err => StatusKind::Err,
            State::Run => StatusKind::Run,
            State::Off => StatusKind::Wait,
        }
    }
}

/// `space`: the room on the folder's drive in GB.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Space {
    /// Free on the folder's drive.
    pub free: f32,
    /// Needed here.
    pub need: f32,
    /// The drive's size; without it the bar spans the free room.
    pub total: Option<f32>,
}

impl Space {
    /// `free` GB free and `need` GB needed, on a drive of unknown size.
    pub fn new(free: f32, need: f32) -> Self {
        Self {
            free,
            need,
            total: None,
        }
    }

    /// The drive's size in GB.
    #[must_use]
    pub fn total(mut self, total: f32) -> Self {
        self.total = Some(total);
        self
    }

    /// Whether the free room is short: less than one and a half times what is needed.
    pub fn low(&self) -> bool {
        self.free < self.need * 1.5
    }

    /// The drive as one bar: what is on it already, what this folder will take, what stays free.
    fn parts(&self) -> Parts {
        let total = self.total.unwrap_or(self.free).max(self.free).max(1.0);
        let need = self.need.min(self.free);
        Parts {
            total,
            used: total - self.free,
            need,
            free: self.free - need,
            known: self.total.is_some(),
        }
    }
}

/// The parts of the drive's bar.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Parts {
    total: f32,
    used: f32,
    need: f32,
    free: f32,
    known: bool,
}

/// What the folder reports (`UiFolder`'s events).
#[derive(Debug)]
pub struct FolderOutput {
    /// The response of the field's input.
    pub response: egui::Response,
    /// `commit`: the typed path, trimmed, when Enter or leaving the field left one other than `path`.
    pub commit: Option<String>,
    /// `browse`: the folder button was clicked.
    pub browse: bool,
    /// `find`: the Find button was clicked.
    pub find: bool,
    /// `open`: the open button was clicked.
    pub open: bool,
}

/// The padding above and under a folder in a list of rows.
pub const GROUP_PAD_Y: f32 = 10.0;
/// The gap between the bar and the line under it.
pub const SPACE_GAP: f32 = 6.0;
/// The gap between the parts of the line under the bar.
pub const INFO_GAP: f32 = 14.0;
/// The size of the line under the bar in rem.
pub const INFO_REM: f32 = 0.88;
/// The side of the dot of a key.
pub const DOT: f32 = 8.0;
/// The gap between the dot of a key and its amount.
pub const KEY_GAP: f32 = 6.0;

/// A slot of the folder.
type Slot<'a> = Box<dyn FnOnce(&mut egui::Ui) + 'a>;

/// What is kept between frames: the typed text and the `path` it was last taken from.
#[derive(Debug, Clone, Default)]
struct Draft {
    text: String,
    path: String,
}

/// The folder (`UiFolder`).
#[must_use]
pub struct Folder<'a> {
    id: egui::Id,
    label: String,
    path: String,
    state: State,
    fixed: bool,
    divided: bool,
    none: Option<String>,
    why: Option<String>,
    find: bool,
    find_off: Option<String>,
    space: Option<Space>,
    extra: Option<Slot<'a>>,
}

/// The drive of `path`: its letter in capitals, or the first part of the path.
pub fn drive(path: &str) -> String {
    let mut chars = path.chars();
    if let (Some(letter), Some(':')) = (chars.next(), chars.next())
        && letter.is_ascii_alphabetic()
    {
        return letter.to_ascii_uppercase().to_string();
    }
    path.split(['\\', '/'])
        .find(|part| !part.is_empty())
        .unwrap_or_default()
        .to_owned()
}

/// An amount of GB as the demo writes it: no more than one decimal, and none for a whole number.
fn gb(amount: f32) -> String {
    format!("{}", (amount * 10.0).round() / 10.0)
}

/// The text after the keys: where the room is.
fn on_drive(parts: &Parts, drive: &str) -> String {
    if parts.known {
        format!("of {} GB on {drive}", gb(parts.total))
    } else {
        format!("on {drive}")
    }
}

/// The keys of the bar: the colour of the dot, the amount, and whether it is drawn in the warning colour.
fn keys(space: &Space, parts: &Parts, c: &Colors) -> Vec<(Color32, String, bool)> {
    let mut keys = Vec::new();
    if parts.known {
        keys.push((c.accent, format!("{} GB used", gb(parts.used)), false));
    }
    keys.push((c.warn, format!("about {} GB needed", gb(space.need)), false));
    keys.push((c.ok, format!("{} GB free", gb(space.free)), space.low()));
    keys
}

impl<'a> Folder<'a> {
    /// The folder `path`, in the field with the id `id` named `label`, in `state`.
    pub fn new(
        id: egui::Id,
        label: impl Into<String>,
        path: impl Into<String>,
        state: State,
    ) -> Self {
        Self {
            id,
            label: label.into(),
            path: path.into(),
            state,
            fixed: false,
            divided: false,
            none: None,
            why: None,
            find: false,
            find_off: None,
            space: None,
            extra: None,
        }
    }

    /// `fixed`: the Toolbox decides this folder; it shows and opens, it is not typed in or picked.
    pub fn fixed(mut self, fixed: bool) -> Self {
        self.fixed = fixed;
        self
    }

    /// `divided`: a line and room above, for a section after another in a card.
    pub fn divided(mut self, divided: bool) -> Self {
        self.divided = divided;
        self
    }

    /// `none`: the hint while there is no path.
    pub fn none(mut self, none: impl Into<String>) -> Self {
        self.none = Some(none.into());
        self
    }

    /// `why`: what the state means: the hint, the error of a wrong folder, and the tooltip of the state icon.
    pub fn why(mut self, why: impl Into<String>) -> Self {
        self.why = Some(why.into());
        self
    }

    /// `find`: the field has the Find button.
    pub fn find(mut self, find: bool) -> Self {
        self.find = find;
        self
    }

    /// Find cannot run now: the button is off, and `why` is its title, so the person reads what is in the way. Only
    /// with [`Folder::find`].
    pub fn find_off(mut self, why: impl Into<String>) -> Self {
        self.find_off = Some(why.into()).filter(|why| !why.is_empty());
        self
    }

    /// `space`: the room on the folder's drive, drawn under the field while the folder is right.
    pub fn space(mut self, space: Space) -> Self {
        self.space = Some(space);
        self
    }

    /// The slot `extra`: more buttons in the field, between Find and the folder.
    pub fn extra(mut self, extra: impl FnOnce(&mut egui::Ui) + 'a) -> Self {
        self.extra = Some(Box::new(extra));
        self
    }

    /// The hint under the field: `none` while there is no path, else `why`; nothing for a wrong folder.
    fn hint(&self) -> Option<&str> {
        if self.state == State::Err {
            None
        } else if self.path.is_empty() && self.none.as_ref().is_some_and(|n| !n.is_empty()) {
            self.none.as_deref()
        } else {
            self.why.as_deref()
        }
    }

    /// Whether the space block is drawn.
    fn shows_space(&self) -> bool {
        self.space.is_some()
            && !self.path.is_empty()
            && matches!(self.state, State::Ok | State::Warn)
    }

    /// Draws the folder and returns what happened in it.
    pub fn show(self, ui: &mut egui::Ui) -> FolderOutput {
        self.draw(ui, None)
    }

    /// [`Folder::show`] with the default slot: what stands between the field and the space block.
    pub fn show_with(
        self,
        ui: &mut egui::Ui,
        slot: impl FnOnce(&mut egui::Ui) + 'a,
    ) -> FolderOutput {
        self.draw(ui, Some(Box::new(slot)))
    }

    fn draw(mut self, ui: &mut egui::Ui, slot: Option<Slot<'_>>) -> FolderOutput {
        let c = tokens::colors(ui);
        let extra = self.extra.take();
        let place = context::place(ui);
        // In a card the folder is a field of the card; in a list of rows it is one row; else it has its own block.
        let frame = match place {
            Some(Place::Panel) => egui::Frame::new(),
            Some(Place::Grouped) => egui::Frame::new().inner_margin(egui::Margin::symmetric(
                tokens::PAD_CARD as i8,
                GROUP_PAD_Y as i8,
            )),
            _ => egui::Frame::new()
                .fill(c.raise)
                .corner_radius(tokens::R_CARD)
                .inner_margin(egui::Margin::same(tokens::PAD_CARD as i8)),
        };
        if self.divided && place == Some(Place::Panel) {
            ui.add_space(tokens::GAP_S);
            let (_, line) = ui.allocate_space(egui::vec2(ui.available_width(), 1.0));
            ui.painter()
                .hline(line.x_range(), line.center().y, Stroke::new(1.0, c.line));
            ui.add_space(tokens::PAD_CARD);
        }
        frame
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                // The field leaves the gap of the grid under itself.
                ui.spacing_mut().item_spacing.y = 0.0;
                let out = self.field(ui, extra);
                if let Some(slot) = slot {
                    slot(ui);
                    ui.add_space(tokens::GAP_L);
                }
                if let Some(space) = self.space.filter(|_| self.shows_space()) {
                    Self::space_block(ui, &c, &space, &drive(&self.path));
                }
                out
            })
            .inner
    }

    /// The field with the state at its start and the buttons at its end.
    fn field(&self, ui: &mut egui::Ui, extra: Option<Slot<'_>>) -> FolderOutput {
        let key = self.id.with("draft");
        let mut draft = state::get::<Draft>(ui.ctx(), key).unwrap_or_else(|| Draft {
            text: self.path.clone(),
            path: self.path.clone(),
        });
        if draft.path != self.path {
            draft.text.clone_from(&self.path);
            draft.path.clone_from(&self.path);
        }
        let (mut find, mut browse, mut open) = (false, false, false);
        let why = self.why.clone().filter(|why| !why.is_empty());
        let mut field = Field::new(self.id, &mut draft.text, self.label.clone())
            .mono(true)
            .ro(self.fixed);
        if self.state == State::Err {
            if let Some(why) = &why {
                field = field.error(why.clone());
            }
        } else if let Some(hint) = self.hint().filter(|hint| !hint.is_empty()) {
            field = field.hint(hint);
        }
        let status = self.state.status();
        let out = field
            .lead(|ui| {
                let mut status = Status::new().kind(status);
                if let Some(why) = why {
                    status = status.title(why);
                }
                status.show(ui);
            })
            .trail(|ui| {
                if self.find {
                    let off = self.find_off.is_some();
                    find = Button::new()
                        .kind(ButtonKind::Ghost)
                        .sm(true)
                        .icon(IconName::Search)
                        .title(self.find_off.as_deref().unwrap_or(FIND))
                        .dis(off)
                        .busy(self.state == State::Run)
                        .show(ui)
                        .clicked();
                }
                if let Some(extra) = extra {
                    extra(ui);
                }
                if !self.fixed {
                    browse = Button::new()
                        .kind(ButtonKind::Ghost)
                        .sm(true)
                        .icon(IconName::Folder)
                        .title(BROWSE)
                        .show(ui)
                        .clicked();
                }
                open = Button::new()
                    .kind(ButtonKind::Ghost)
                    .sm(true)
                    .icon(IconName::Ext)
                    .title(OPEN)
                    .dis(self.path.is_empty() || self.state == State::Err)
                    .show(ui)
                    .clicked();
            })
            .show(ui);
        let typed = draft.text.trim().to_owned();
        let commit = ((out.enter || out.blur) && typed != self.path).then_some(typed);
        state::set(ui.ctx(), key, draft);
        FolderOutput {
            response: out.response,
            commit,
            browse,
            find,
            open,
        }
    }

    /// The space block: the drive's bar and under it the keys and where the room is, in the middle.
    fn space_block(ui: &mut egui::Ui, c: &Colors, space: &Space, drive: &str) {
        let parts = space.parts();
        Bar::new()
            .segs(vec![
                BarSeg::new(SegKind::Ready, parts.used).label(USED_ALREADY),
                BarSeg::new(SegKind::Hitch, parts.need).label(NEEDED_HERE),
                BarSeg::new(SegKind::Ok, parts.free).label(FREE),
            ])
            .total(parts.total)
            .show(ui);
        ui.add_space(SPACE_GAP);
        let font = tokens::regular(ui, tokens::rem(INFO_REM));
        let keys: Vec<_> = keys(space, &parts, c)
            .into_iter()
            .map(|(dot, amount, low)| {
                let colour = if low { c.warn } else { c.text };
                let words = ui
                    .painter()
                    .layout_no_wrap(amount.clone(), font.clone(), colour);
                (dot, amount, colour, words)
            })
            .collect();
        let after = on_drive(&parts, drive);
        let after_w = ui
            .painter()
            .layout_no_wrap(after.clone(), tokens::regular(ui, tokens::FS), c.muted)
            .size()
            .x;
        let keys_w: f32 = keys
            .iter()
            .map(|(_, _, _, words)| DOT + KEY_GAP + words.size().x + INFO_GAP)
            .sum();
        let height = keys
            .iter()
            .map(|(_, _, _, words)| words.size().y)
            .fold(DOT, f32::max);
        let (_, line) = ui.allocate_space(egui::vec2(ui.available_width(), height));
        let start = line.center().x - f32::midpoint(keys_w, after_w);
        let room = egui::Rect::from_min_max(egui::pos2(start, line.top()), line.right_bottom());
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(room)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        child.spacing_mut().item_spacing.x = INFO_GAP;
        for (dot, amount, colour, words) in keys {
            let size = egui::vec2(DOT + KEY_GAP + words.size().x, words.size().y);
            let (rect, response) = child.allocate_exact_size(size, egui::Sense::hover());
            response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, &amount));
            let centre = egui::pos2(rect.left() + DOT / 2.0, rect.center().y);
            child.painter().circle_filled(centre, DOT / 2.0, dot);
            child.painter().galley(
                egui::pos2(rect.left() + DOT + KEY_GAP, rect.top()),
                words,
                colour,
            );
        }
        Text::new().text(after).show(&mut child);
    }
}

crate::texts!(DEMO {
    DEMO_GAME = "Game folder";
    DEMO_GAME_PATH = "D:\\Games\\Fallout New Vegas";
    DEMO_GAME_WHY = "Fallout: New Vegas found here";
    DEMO_DOWNLOADS = "Downloads folder";
    DEMO_NONE = "No folder chosen yet";
    DEMO_WRONG = "Mods folder";
    DEMO_WRONG_PATH = "E:\\Mods";
    DEMO_WRONG_WHY = "This folder does not exist";
    DEMO_FIXED = "Toolbox folder";
    DEMO_FIXED_PATH = "/home/courier/.local/share/raul";
});

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let key = ui.scope_id().with("folder-demo");
    state::with(
        ui,
        key,
        || DEMO_GAME_PATH.to_owned(),
        |ui, game| {
            let out = Folder::new(
                egui::Id::unique("folder-demo-game"),
                DEMO_GAME,
                game.clone(),
                State::Ok,
            )
            .why(DEMO_GAME_WHY)
            .find(true)
            .space(Space::new(142.0, 60.0).total(500.0))
            .show(ui);
            if let Some(path) = out.commit {
                *game = path;
            }
            ui.add_space(tokens::GAP_L);
            Folder::new(
                egui::Id::unique("folder-demo-downloads"),
                DEMO_DOWNLOADS,
                "",
                State::Off,
            )
            .none(DEMO_NONE)
            .find(true)
            .show(ui);
            ui.add_space(tokens::GAP_L);
            Folder::new(
                egui::Id::unique("folder-demo-wrong"),
                DEMO_WRONG,
                DEMO_WRONG_PATH,
                State::Err,
            )
            .why(DEMO_WRONG_WHY)
            .show(ui);
            ui.add_space(tokens::GAP_L);
            Folder::new(
                egui::Id::unique("folder-demo-fixed"),
                DEMO_FIXED,
                DEMO_FIXED_PATH,
                State::Warn,
            )
            .fixed(true)
            .space(Space::new(20.0, 18.0))
            .show(ui);
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    const TEXT: egui::Role = egui::Role::TextInput;

    fn colours() -> Colors {
        Colors::of(theme::Display::default())
    }

    fn id() -> egui::Id {
        egui::Id::unique("folder")
    }

    /// The page: the folder and what it reported.
    #[derive(Default)]
    struct Page {
        path: String,
        commits: Vec<String>,
        browse: u32,
        find: u32,
        open: u32,
        extra: u32,
    }

    fn page(ui: &mut egui::Ui, page: &mut Page) {
        let mut extra = false;
        let out = Folder::new(id(), "Game folder", page.path.clone(), State::Ok)
            .why("Found here")
            .find(true)
            .extra(|ui| {
                extra = Button::new().label("Reset").sm(true).show(ui).clicked();
            })
            .show(ui);
        page.extra += u32::from(extra);
        page.browse += u32::from(out.browse);
        page.find += u32::from(out.find);
        page.open += u32::from(out.open);
        if let Some(path) = out.commit {
            page.commits.push(path.clone());
            page.path = path;
        }
    }

    #[test]
    fn the_drive_is_the_letter_or_the_first_part() {
        assert_eq!(drive("d:\\Games\\New Vegas"), "D");
        assert_eq!(drive("C:/Games"), "C");
        assert_eq!(drive("/home/courier/games"), "home");
        assert_eq!(drive("\\\\server\\share"), "server");
        assert_eq!(drive("1:/x"), "1:");
        assert_eq!(drive(""), "");
    }

    #[test]
    fn the_bar_shows_what_is_used_needed_and_free() {
        let known = Space::new(142.0, 60.0).total(500.0);
        assert_eq!(
            known.parts(),
            Parts {
                total: 500.0,
                used: 358.0,
                need: 60.0,
                free: 82.0,
                known: true
            }
        );
        assert!(!known.low());
        let unknown = Space::new(20.0, 18.0);
        assert_eq!(
            unknown.parts(),
            Parts {
                total: 20.0,
                used: 0.0,
                need: 18.0,
                free: 2.0,
                known: false
            }
        );
        assert!(unknown.low());
        // More is needed than is free: the bar never asks for more than the free room.
        let short = Space::new(5.0, 30.0).total(4.0);
        assert_eq!(short.parts().total, 5.0);
        assert_eq!(short.parts().need, 5.0);
        assert_eq!(short.parts().free, 0.0);
        assert_eq!(Space::new(0.0, 0.0).parts().total, 1.0);
    }

    #[test]
    fn the_keys_and_the_words_after_them() {
        let c = colours();
        let known = Space::new(142.0, 60.5).total(500.0);
        assert_eq!(
            keys(&known, &known.parts(), &c),
            [
                (c.accent, "358 GB used".to_owned(), false),
                (c.warn, "about 60.5 GB needed".to_owned(), false),
                (c.ok, "142 GB free".to_owned(), false),
            ]
        );
        assert_eq!(on_drive(&known.parts(), "D"), "of 500 GB on D");
        let unknown = Space::new(20.0, 18.0);
        assert_eq!(
            keys(&unknown, &unknown.parts(), &c),
            [
                (c.warn, "about 18 GB needed".to_owned(), false),
                (c.ok, "20 GB free".to_owned(), true),
            ]
        );
        assert_eq!(on_drive(&unknown.parts(), "home"), "on home");
        assert_eq!(gb(12.34), "12.3");
    }

    #[test]
    fn the_state_picks_the_status_the_hint_and_the_space_block() {
        assert_eq!(State::Ok.status(), StatusKind::Ok);
        assert_eq!(State::Warn.status(), StatusKind::Warn);
        assert_eq!(State::Err.status(), StatusKind::Err);
        assert_eq!(State::Run.status(), StatusKind::Run);
        assert_eq!(State::Off.status(), StatusKind::Wait);
        let space = Space::new(10.0, 1.0);
        let empty = Folder::new(id(), "x", "", State::Off)
            .none("No folder yet")
            .why("Why")
            .space(space);
        assert_eq!(empty.hint(), Some("No folder yet"));
        assert!(!empty.shows_space(), "no path");
        let set = Folder::new(id(), "x", "D:\\x", State::Warn)
            .none("No folder yet")
            .why("Why")
            .space(space);
        assert_eq!(set.hint(), Some("Why"));
        assert!(set.shows_space());
        let wrong = Folder::new(id(), "x", "D:\\x", State::Err)
            .why("Why")
            .space(space);
        assert_eq!(wrong.hint(), None);
        assert!(!wrong.shows_space());
        assert!(!Folder::new(id(), "x", "D:\\x", State::Ok).shows_space());
        assert_eq!(Folder::new(id(), "x", "", State::Off).hint(), None);
    }

    #[test]
    fn the_field_holds_the_path_and_its_buttons_report() {
        let mut h = testing::harness_state(
            Page {
                path: "D:\\Games".to_owned(),
                ..Page::default()
            },
            page,
        );
        h.run_steps(2);
        let field = h.get_by_role_and_label(TEXT, "Game folder");
        assert_eq!(field.accesskit_node().value().as_deref(), Some("D:\\Games"));
        // The words are also the tooltip of the state icon, so the hint is found by what is painted.
        assert_eq!(
            testing::text_colour(&h, "Found here"),
            Some(colours().muted),
            "the hint"
        );
        for (label, _) in [(FIND, 0), (BROWSE, 1), (OPEN, 2), ("Reset", 3)] {
            testing::node(&h, egui::Role::Button, label).click();
            h.run_steps(2);
        }
        let state = h.state();
        assert_eq!(
            (state.find, state.browse, state.open, state.extra),
            (1, 1, 1, 1)
        );
        let find = testing::node(&h, egui::Role::Button, FIND).rect();
        let extra = testing::node(&h, egui::Role::Button, "Reset").rect();
        let browse = testing::node(&h, egui::Role::Button, BROWSE).rect();
        let open = testing::node(&h, egui::Role::Button, OPEN).rect();
        assert!(find.right() <= extra.left() && extra.right() <= browse.left());
        assert!(browse.right() <= open.left());
        assert!(h.state().commits.is_empty());
    }

    #[test]
    fn find_that_cannot_run_is_off_and_says_why() {
        let why = "Find is not in this build yet.";
        let mut h = testing::harness_state(0_u32, |ui, found| {
            let out = Folder::new(id(), "Game folder", "", State::Err)
                .find(true)
                .find_off(why)
                .show(ui);
            *found += u32::from(out.find);
        });
        h.run_steps(2);
        assert!(h.query_by_role_and_label(egui::Role::Button, FIND).is_none());
        let button = testing::node(&h, egui::Role::Button, why);
        assert!(button.accesskit_node().is_disabled());
        button.click();
        h.run_steps(2);
        assert_eq!(*h.state(), 0, "an off Find does not report a press");
        // An empty reason is no reason.
        let h = testing::harness(|ui| {
            Folder::new(id(), "Game folder", "", State::Err)
                .find(true)
                .find_off("")
                .show(ui);
        });
        assert!(!testing::node(&h, egui::Role::Button, FIND).accesskit_node().is_disabled());
    }

    #[test]
    fn enter_commits_the_typed_path_trimmed_and_only_when_it_changed() {
        let mut h = testing::harness_state(Page::default(), page);
        h.get_by_role_and_label(TEXT, "Game folder").focus();
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(2);
        assert!(h.state().commits.is_empty(), "nothing changed");
        h.get_by_role_and_label(TEXT, "Game folder").focus();
        h.run_steps(2);
        h.get_by_role_and_label(TEXT, "Game folder")
            .type_text(" E:/Mods ");
        h.run_steps(2);
        assert!(h.state().commits.is_empty(), "typing alone commits nothing");
        h.key_press(egui::Key::Enter);
        h.run_steps(3);
        assert_eq!(h.state().commits, ["E:/Mods"]);
        assert_eq!(h.state().path, "E:/Mods");
    }

    #[test]
    fn the_typed_text_follows_the_path_when_the_page_changes_it() {
        let mut h = testing::harness_state("D:/One".to_owned(), |ui, path| {
            Folder::new(id(), "Game folder", path.clone(), State::Ok).show(ui);
        });
        "D:/Two".clone_into(h.state_mut());
        h.run_steps(2);
        let field = h.get_by_role_and_label(TEXT, "Game folder");
        assert_eq!(field.accesskit_node().value().as_deref(), Some("D:/Two"));
    }

    #[test]
    fn a_fixed_folder_has_no_picker_and_a_wrong_or_empty_one_cannot_be_opened() {
        let h = testing::harness(|ui| {
            Folder::new(id(), "Toolbox folder", "/opt/raul", State::Ok)
                .fixed(true)
                .show(ui);
            Folder::new(
                egui::Id::unique("wrong"),
                "Mods folder",
                "E:/Mods",
                State::Err,
            )
            .why("This folder does not exist")
            .show(ui);
        });
        assert_eq!(h.query_all_by_label(BROWSE).count(), 1);
        assert_eq!(h.query_all_by_label(FIND).count(), 0);
        let opens: Vec<_> = h.query_all_by_label(OPEN).collect();
        assert_eq!(opens.len(), 2);
        assert!(!opens[0].accesskit_node().is_disabled());
        assert!(opens[1].accesskit_node().is_disabled());
        assert_eq!(h.query_all_by_role(egui::Role::Alert).count(), 1);
        assert_eq!(
            testing::text_colour(&h, "This folder does not exist"),
            Some(colours().err)
        );
    }

    #[test]
    fn the_space_block_has_the_bar_and_the_keys_in_the_middle() {
        let c = colours();
        let h = testing::harness(|ui| {
            Folder::new(id(), "Game folder", "D:/Games", State::Ok)
                .space(Space::new(20.0, 18.0).total(500.0))
                .show(ui);
        });
        assert_eq!(
            h.query_all_by_role(egui::Role::ProgressIndicator).count(),
            1
        );
        let used = h.get_by_label("480 GB used").rect();
        let need = h.get_by_label("about 18 GB needed").rect();
        let free = h.get_by_label("20 GB free").rect();
        let after = h.get_by_label("of 500 GB on D").rect();
        testing::assert_close(need.left() - used.right(), INFO_GAP);
        testing::assert_close(free.left() - need.right(), INFO_GAP);
        let room = testing::probe(|ui| ui.max_rect());
        assert!(
            (f32::midpoint(used.left(), after.right()) - room.center().x).abs() < 2.0,
            "{used:?} {after:?}"
        );
        assert_eq!(testing::text_colour(&h, "20 GB free"), Some(c.warn));
        assert_eq!(testing::text_colour(&h, "480 GB used"), Some(c.text));
        assert_eq!(testing::text_colour(&h, "of 500 GB on D"), Some(c.muted));
        let block = testing::rects(&h)
            .into_iter()
            .find(|r| {
                r.fill == c.raise && r.corner_radius == egui::CornerRadius::from(tokens::R_CARD)
            })
            .expect("the block");
        testing::assert_close(block.rect.width(), room.width());
    }

    #[test]
    fn the_place_decides_the_block() {
        let c = colours();
        let block = |h: &egui_kittest::Harness<'_>| {
            testing::rects(h).into_iter().any(|r| {
                r.fill == c.raise && r.corner_radius == egui::CornerRadius::from(tokens::R_CARD)
            })
        };
        let left = |h: &egui_kittest::Harness<'_>| {
            h.get_by_role_and_label(TEXT, "Game folder").rect().left()
        };
        let own = testing::harness(|ui| {
            Folder::new(id(), "Game folder", "D:/Games", State::Ok).show(ui);
        });
        assert!(block(&own));
        let grouped = testing::harness(|ui| {
            context::in_place(ui, Place::Grouped, |ui| {
                Folder::new(id(), "Game folder", "D:/Games", State::Ok).show(ui);
            });
        });
        assert!(!block(&grouped));
        testing::assert_close(left(&grouped), left(&own));
        let panel = testing::harness(|ui| {
            context::in_place(ui, Place::Panel, |ui| {
                Folder::new(id(), "Game folder", "D:/Games", State::Ok)
                    .divided(true)
                    .show(ui);
            });
        });
        assert!(!block(&panel));
        testing::assert_close(left(&own) - left(&panel), tokens::PAD_CARD);
        let top = |h: &egui_kittest::Harness<'_>| {
            h.get_by_role_and_label(TEXT, "Game folder").rect().top()
        };
        assert!(top(&panel) > top(&grouped), "the line and its room above");
    }

    #[test]
    fn the_default_slot_stands_under_the_field_and_the_demo_draws() {
        let h = testing::harness(|ui| {
            Folder::new(id(), "Game folder", "D:/Games", State::Ok)
                .space(Space::new(100.0, 10.0))
                .show_with(ui, |ui| {
                    ui.label("Between");
                });
        });
        let field = h.get_by_role_and_label(TEXT, "Game folder").rect();
        let between = h.get_by_label("Between").rect();
        let bar = h.get_by_role(egui::Role::ProgressIndicator).rect();
        assert!(field.bottom() < between.top() && between.bottom() < bar.top());
        let mut demo = testing::harness(demo);
        demo.run_steps(2);
        assert!(demo.query_by_label(DEMO_NONE).is_some());
        assert!(demo.query_by_label("of 500 GB on D").is_some());
    }
}
