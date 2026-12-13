// SPDX-License-Identifier: GPL-3.0-only
//! The port of `UiIni.vue`: the INI files of the game. The files stand on the left (the mods' own under From
//! mods), the lines of the open file on the right, grouped by `[Section]` under a search field. A line is a fixed
//! value (set by an option, with a link to it, or by a mod, with a tag) or one to edit. The files are names, the
//! lines are data: the page maps them to its actions. `file` and `q` are the models; `edit` gives a line's id and
//! its new text, `go` the id of the option a line links to.
//!
//! The open file is a pressed button here, because the accessibility tree of egui has no `aria-current`.

use super::button::{Button, Kind as ButtonKind};
use super::context::{self, Place};
use super::field::{self, Field};
use super::search::Search;
use super::set_row::{self, SetRow};
use super::tag::Tag;
use super::tokens::{self, Colors};
use super::types::{IconName, Tone};
use eframe::egui::{self, Color32, Stroke};
use std::sync::Arc;

crate::texts!(TEXTS {
    FILES = "INI files";
    FROM_MODS = "From mods";
    SEARCH = "Search lines";
});

/// One line of a file (`IniLine`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IniLine {
    /// What `edit` names the line by.
    pub id: String,
    /// The key of the line.
    pub key: String,
    /// Its value.
    pub value: String,
    /// A text field; else the value shows muted.
    pub edit: bool,
    /// The line the user was sent to.
    pub hl: bool,
    /// A warning tag after the value (Edited here, Overridden by Look).
    pub tag: Option<String>,
    /// The id of the option that sets this line.
    pub link: Option<String>,
    /// The title of the link button.
    pub link_title: Option<String>,
    /// The focus key of the field: it replaces [`Ini::field_id`].
    pub k: Option<egui::Id>,
}

impl IniLine {
    /// The line `key = value` with the id `id`: a fixed value.
    pub fn new(id: impl Into<String>, key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            key: key.into(),
            value: value.into(),
            ..Self::default()
        }
    }

    /// `edit`: the value is a text field.
    #[must_use]
    pub fn edit(mut self, edit: bool) -> Self {
        self.edit = edit;
        self
    }

    /// `hl`: the line the user was sent to.
    #[must_use]
    pub fn hl(mut self, hl: bool) -> Self {
        self.hl = hl;
        self
    }

    /// `tag`: a warning tag after the value.
    #[must_use]
    pub fn tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    /// `link` and `linkTitle`: the option that sets this line, and the title of the button that goes to it.
    #[must_use]
    pub fn link(mut self, link: impl Into<String>, title: impl Into<String>) -> Self {
        self.link = Some(link.into());
        self.link_title = Some(title.into());
        self
    }

    /// `k`: the focus key of the field.
    #[must_use]
    pub fn k(mut self, k: egui::Id) -> Self {
        self.k = Some(k);
        self
    }
}

/// The lines under one `[Section]` (`IniSection`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IniSection {
    /// The name between the brackets.
    pub name: String,
    /// The lines.
    pub lines: Vec<IniLine>,
}

impl IniSection {
    /// The section `name` with its lines.
    pub fn new(name: impl Into<String>, lines: impl Into<Vec<IniLine>>) -> Self {
        Self {
            name: name.into(),
            lines: lines.into(),
        }
    }
}

/// What the files report (`UiIni`'s events).
#[derive(Debug)]
pub struct IniOutput {
    /// The response of the whole component: `changed()` says `file` or `q` moved.
    pub response: egui::Response,
    /// `edit`: the id of a line and its new text.
    pub edit: Option<(String, String)>,
    /// `go`: the id of the option a line links to.
    pub go: Option<String>,
}

/// The width of the column of files.
pub const FILES_W: f32 = 160.0;
/// The gap between the files.
pub const FILE_GAP: f32 = 2.0;
/// The padding at the sides of a sub-heading and of the line for nothing.
pub const SUB_PAD_X: f32 = 10.0;
/// The padding at the sides of a `[Section]` line.
pub const SEC_PAD_X: f32 = 6.0;
/// The size of a sub-heading in rem.
pub const SUB_REM: f32 = 0.8;
/// The size of a file's name in rem: 0.9 em of the button's 0.86 rem.
pub const FILE_REM: f32 = 0.86 * 0.9;
/// The size of the line for nothing in rem.
pub const NONE_REM: f32 = 0.9;
/// The size of a `[Section]` line in rem.
pub const SEC_REM: f32 = 0.82;
/// The size of a fixed value in em of the text.
pub const VALUE_EM: f32 = 0.9;
/// Under this width the files stand over the lines, and a line's field under its key. The demo's grid has no room
/// for the 160 px of files beside a line in a small window.
pub const NARROW: f32 = 600.0;

/// The INI files (`UiIni`).
#[derive(Debug)]
#[must_use]
pub struct Ini<'a> {
    file: &'a mut String,
    q: &'a mut String,
    files: &'a [String],
    mods: &'a [String],
    none: String,
    ph: String,
    sections: &'a [IniSection],
    ro: Option<String>,
    empty: String,
}

/// `text` on one line, cut with an ellipsis where it is wider than `width`.
fn elided(
    ui: &egui::Ui,
    text: &str,
    font: egui::FontId,
    colour: Color32,
    width: f32,
) -> Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, colour);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
    ui.painter().layout_job(job)
}

/// A line of muted words with padding around it: a sub-heading, a `[Section]`, or the line for nothing.
fn words(
    ui: &mut egui::Ui,
    text: &str,
    font: egui::FontId,
    pad: egui::Vec2,
    below: f32,
    role: egui::Role,
) {
    let muted = tokens::colors(ui).muted;
    let width = ui.available_width();
    let galley = ui
        .painter()
        .layout(text.to_owned(), font, muted, (width - 2.0 * pad.x).max(0.0));
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(width, pad.y + galley.size().y + below),
        egui::Sense::hover(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(role, true, text));
    if ui.is_rect_visible(rect) {
        ui.painter()
            .galley(rect.min + egui::vec2(pad.x, pad.y), galley, muted);
    }
}

impl<'a> Ini<'a> {
    /// The files `files` and the mods' own `mods`, with the lines of the open one in `sections`. `file` (the
    /// `v-model:file`) is the open file and `q` (`v-model:q`) the search text. `none` stands under From mods when
    /// there are none, `ph` is the placeholder of the search field, `empty` stands where no line is found.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        file: &'a mut String,
        q: &'a mut String,
        files: &'a [String],
        mods: &'a [String],
        none: impl Into<String>,
        ph: impl Into<String>,
        sections: &'a [IniSection],
        empty: impl Into<String>,
    ) -> Self {
        Self {
            file,
            q,
            files,
            mods,
            none: none.into(),
            ph: ph.into(),
            sections,
            ro: None,
            empty: empty.into(),
        }
    }

    /// `ro`: a note after the search field (Read only: the mod owns this file).
    pub fn ro(mut self, ro: impl Into<String>) -> Self {
        self.ro = Some(ro.into());
        self
    }

    /// The id of the field of the line `id`, unless the line has a `k`.
    pub fn field_id(id: &str) -> egui::Id {
        egui::Id::unique(("ui-ini", id))
    }

    /// Draws the files and the lines and returns what happened in them.
    pub fn show(self, ui: &mut egui::Ui) -> IniOutput {
        let c = tokens::colors(ui);
        let room = ui.available_rect_before_wrap();
        let column = |rect: egui::Rect| {
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(egui::Layout::top_down(egui::Align::Min))
        };
        let narrow = room.width() < NARROW;
        let files_w = if narrow { room.width() } else { FILES_W };
        let files_room = egui::Rect::from_min_size(room.min, egui::vec2(files_w, room.height()));
        let mut changed = false;

        let builder = column(files_room)
            .accessibility_role(egui::Role::Group)
            .accessibility_label(FILES);
        let mut left = ui.new_child(builder);
        left.spacing_mut().item_spacing.y = FILE_GAP;
        let sub = tokens::semibold(&left, tokens::rem(SUB_REM));
        let sub_pad = egui::vec2(SUB_PAD_X, tokens::GAP_L);
        words(
            &mut left,
            FILES,
            sub.clone(),
            sub_pad,
            tokens::GAP_S,
            egui::Role::Label,
        );
        let mut picked = None;
        for name in self.files {
            if file_button(&mut left, &c, name, *name == *self.file).clicked() {
                picked = Some(name);
            }
        }
        words(
            &mut left,
            FROM_MODS,
            sub,
            sub_pad,
            tokens::GAP_S,
            egui::Role::Label,
        );
        for name in self.mods {
            if file_button(&mut left, &c, name, *name == *self.file).clicked() {
                picked = Some(name);
            }
        }
        if self.mods.is_empty() {
            Self::nothing(&mut left, &self.none);
        }
        if let Some(name) = picked.filter(|name| **name != *self.file) {
            self.file.clone_from(name);
            changed = true;
        }

        // Beside the files, or under them in a window too small for both.
        let main_room = if narrow {
            egui::Rect::from_min_max(
                egui::pos2(room.left(), left.min_rect().bottom() + tokens::GAP_L),
                room.max,
            )
        } else {
            egui::Rect::from_min_max(
                egui::pos2(room.left() + FILES_W + tokens::GAP_L, room.top()),
                room.max,
            )
        };
        let mut main = ui.new_child(column(main_room));
        main.spacing_mut().item_spacing.y = 0.0;
        main.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = tokens::GAP_L;
            changed |= Search::new(self.q, SEARCH)
                .ph(self.ph)
                .grow(true)
                .show(ui)
                .changed();
            if let Some(ro) = self.ro.filter(|ro| !ro.is_empty()) {
                let font = tokens::regular(ui, tokens::FS);
                ui.label(egui::RichText::new(ro).font(font).color(c.muted));
            }
        });
        main.add_space(tokens::GAP_S);
        if self.sections.is_empty() {
            Self::nothing(&mut main, &self.empty);
        }
        let (mut edit, mut go) = (None, None);
        let count = self.sections.len();
        for (n, section) in self.sections.iter().enumerate() {
            let font = tokens::mono(&main, tokens::rem(SEC_REM));
            words(
                &mut main,
                &format!("[{}]", section.name),
                font,
                egui::vec2(SEC_PAD_X, tokens::GAP_L),
                tokens::GAP_S,
                egui::Role::Label,
            );
            for (i, line) in section.lines.iter().enumerate() {
                // Only the last row of the last section is the last child of the lines: no line under it.
                let last = n + 1 == count && i + 1 == section.lines.len();
                Self::line(&mut main, &c, line, last, narrow, &mut edit, &mut go);
            }
        }

        let used = left.min_rect().union(main.min_rect());
        let mut response = ui.allocate_rect(used, egui::Sense::hover());
        if changed {
            response.mark_changed();
        }
        IniOutput { response, edit, go }
    }

    /// The muted line that says there is nothing.
    fn nothing(ui: &mut egui::Ui, text: &str) {
        let font = tokens::regular(ui, tokens::rem(NONE_REM));
        words(
            ui,
            text,
            font,
            egui::vec2(SUB_PAD_X, tokens::GAP_M),
            tokens::GAP_M,
            egui::Role::Label,
        );
    }

    /// One line: its key, then its field or its fixed value, its tag and the link to its option.
    fn line(
        ui: &mut egui::Ui,
        c: &Colors,
        line: &IniLine,
        last: bool,
        narrow: bool,
        edit: &mut Option<(String, String)>,
        go: &mut Option<String>,
    ) {
        let id = line.k.unwrap_or_else(|| Self::field_id(&line.id));
        if narrow && line.edit {
            // The key and its tag on one row, the field under it, as wide as the row.
            SetRow::new(line.key.clone())
                .for_id(id)
                .mono(true)
                .hl(line.hl)
                .last(true)
                .show_with(ui, |ui| Self::marks(ui, line, go));
            let width = ui.available_width() - 2.0 * set_row::PAD_X;
            ui.horizontal(|ui| {
                ui.add_space(set_row::PAD_X);
                Self::field(ui, id, line, width, edit);
            });
            ui.add_space(set_row::PAD_Y);
            if !last {
                let y = ui.cursor().top();
                ui.painter()
                    .hline(ui.max_rect().x_range(), y - 0.5, egui::Stroke::new(1.0, c.line));
            }
            return;
        }
        SetRow::new(line.key.clone())
            .for_id(id)
            .mono(true)
            .dim(!line.edit)
            .hl(line.hl)
            .last(last)
            .show_with(ui, |ui| {
                if line.edit {
                    // The field of a row: as wide as a compact field, with no room of its own under it.
                    Self::field(ui, id, line, field::WIDTH_COMPACT, edit);
                } else {
                    let font = tokens::mono(ui, tokens::FS * VALUE_EM);
                    ui.label(egui::RichText::new(&line.value).font(font).color(c.muted));
                }
                Self::marks(ui, line, go);
            });
    }

    /// The text field of an editable line, `width` wide.
    fn field(
        ui: &mut egui::Ui,
        id: egui::Id,
        line: &IniLine,
        width: f32,
        edit: &mut Option<(String, String)>,
    ) {
        let size = egui::vec2(width, field::HEIGHT_COMPACT);
        let column = egui::Layout::top_down(egui::Align::Min);
        ui.allocate_ui_with_layout(size, column, |ui| {
            context::in_place(ui, Place::Row, |ui| {
                let mut value = line.value.clone();
                let out = Field::new(id, &mut value, line.key.clone())
                    .mono(true)
                    .compact(true)
                    .show(ui);
                if out.response.changed() {
                    *edit = Some((line.id.clone(), value));
                }
            });
        });
    }

    /// The tag after a line's value and the link to the option that sets it.
    fn marks(ui: &mut egui::Ui, line: &IniLine, go: &mut Option<String>) {
        if let Some(tag) = &line.tag {
            Tag::new(tag.clone()).tone(Tone::Warn).show(ui);
        }
        if let Some(link) = &line.link {
            let mut button = Button::new().kind(ButtonKind::Ghost).icon(IconName::Link);
            if let Some(title) = &line.link_title {
                button = button.title(title.clone());
            }
            if button.show(ui).clicked() {
                *go = Some(link.clone());
            }
        }
    }
}

/// One file of the list: its name in the code font; the open one is raised.
fn file_button(ui: &mut egui::Ui, c: &Colors, name: &str, on: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), tokens::H),
        egui::Sense::click(),
    );
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, name));
    if ui.is_rect_visible(rect) {
        if on {
            ui.painter().rect_filled(rect, tokens::BTN_R, c.raise2);
        }
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect.expand(tokens::FOCUS_OFFSET),
                tokens::BTN_R,
                Stroke::new(tokens::FOCUS_WIDTH, c.focus),
                egui::StrokeKind::Outside,
            );
        }
        let colour = if on || response.hovered() {
            c.text
        } else {
            c.muted
        };
        let galley = elided(
            ui,
            name,
            tokens::mono(ui, tokens::rem(FILE_REM)),
            colour,
            rect.width() - 2.0 * tokens::GAP_M,
        );
        let at = egui::pos2(
            rect.left() + tokens::GAP_M,
            rect.center().y - galley.size().y / 2.0,
        );
        ui.painter().galley(at, galley, colour);
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

crate::texts!(DEMO {
    DEMO_NONE = "No mod brings its own INI file.";
    DEMO_PH = "Search the lines of this file";
    DEMO_EMPTY = "No line matches the search.";
    DEMO_RO = "Read only: the mod owns this file";
    DEMO_EDITED = "Edited here";
    DEMO_GO = "Go to the option that sets this line";
});

/// What the gallery demo keeps between frames.
#[derive(Debug, Clone)]
struct DemoState {
    file: String,
    q: String,
    fov: String,
}

/// The gallery demo of this component.
pub fn demo(ui: &mut egui::Ui) {
    let files = ["Fallout.ini".to_owned(), "FalloutPrefs.ini".to_owned()];
    let mods = ["Stewie Tweaks.ini".to_owned()];
    let key = ui.scope_id().with("ini-demo");
    super::state::with(
        ui,
        key,
        || DemoState {
            file: "Fallout.ini".to_owned(),
            q: String::new(),
            fov: "75".to_owned(),
        },
        |ui, state| {
            let all = [
                IniSection::new(
                    "Display",
                    [
                        IniLine::new("fov", "fDefaultFOV", state.fov.clone())
                            .edit(true)
                            .tag(DEMO_EDITED),
                        IniLine::new("res", "iSize W", "1920").link("resolution", DEMO_GO),
                    ],
                ),
                IniSection::new(
                    "General",
                    [IniLine::new("ai", "bUseThreadedAI", "1").hl(true)],
                ),
            ];
            let needle = state.q.to_lowercase();
            let sections: Vec<IniSection> = all
                .into_iter()
                .filter_map(|section| {
                    let lines: Vec<IniLine> = section
                        .lines
                        .into_iter()
                        .filter(|line| line.key.to_lowercase().contains(&needle))
                        .collect();
                    (!lines.is_empty()).then(|| IniSection::new(section.name, lines))
                })
                .collect();
            let own = state.file == mods[0];
            let mut ini = Ini::new(
                &mut state.file,
                &mut state.q,
                &files,
                &mods,
                DEMO_NONE,
                DEMO_PH,
                &sections,
                DEMO_EMPTY,
            );
            if own {
                ini = ini.ro(DEMO_RO);
            }
            if let Some((_, value)) = ini.show(ui).edit {
                state.fov = value;
            }
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme;
    use crate::ui::testing;
    use egui_kittest::kittest::{NodeT, Queryable};

    fn colours() -> Colors {
        Colors::of(theme::Display::default())
    }

    /// The page: the models, the data and what was reported.
    struct Page {
        file: String,
        q: String,
        mods: Vec<String>,
        sections: Vec<IniSection>,
        ro: Option<String>,
        edits: Vec<(String, String)>,
        goes: Vec<String>,
        changes: u32,
    }

    fn sections() -> Vec<IniSection> {
        vec![
            IniSection::new(
                "Display",
                [
                    IniLine::new("fov", "fDefaultFOV", "75")
                        .edit(true)
                        .tag("Edited here"),
                    IniLine::new("res", "iSize W", "1920").link("resolution", "Go to Resolution"),
                ],
            ),
            IniSection::new(
                "General",
                [IniLine::new("ai", "bUseThreadedAI", "1")
                    .hl(true)
                    .edit(true)
                    .k(egui::Id::unique("ai-key"))],
            ),
        ]
    }

    fn start() -> Page {
        Page {
            file: "Fallout.ini".to_owned(),
            q: String::new(),
            mods: vec!["Stewie Tweaks.ini".to_owned()],
            sections: sections(),
            ro: None,
            edits: Vec::new(),
            goes: Vec::new(),
            changes: 0,
        }
    }

    fn page(ui: &mut egui::Ui, page: &mut Page) {
        let files = ["Fallout.ini".to_owned(), "FalloutPrefs.ini".to_owned()];
        let mut ini = Ini::new(
            &mut page.file,
            &mut page.q,
            &files,
            &page.mods,
            "No mod brings its own",
            "Search this file",
            &page.sections,
            "No line matches",
        );
        if let Some(ro) = &page.ro {
            ini = ini.ro(ro.clone());
        }
        let out = ini.show(ui);
        page.changes += u32::from(out.response.changed());
        if let Some((id, value)) = out.edit {
            for line in page.sections.iter_mut().flat_map(|s| s.lines.iter_mut()) {
                if line.id == id {
                    line.value.clone_from(&value);
                }
            }
            page.edits.push((id, value));
        }
        page.goes.extend(out.go);
    }

    #[test]
    fn the_files_are_a_group_of_buttons_and_a_click_opens_one() {
        use egui::accesskit::Toggled;
        let c = colours();
        let mut h = testing::harness_state(start(), page);
        h.run_steps(2);
        let group = h.get_by_role_and_label(egui::Role::Group, FILES);
        assert!(
            group
                .query_by_role_and_label(egui::Role::Button, "FalloutPrefs.ini")
                .is_some()
        );
        let open = testing::node(&h, egui::Role::Button, "Fallout.ini");
        assert_eq!(open.accesskit_node().toggled(), Some(Toggled::True));
        testing::assert_close(open.rect().width(), FILES_W);
        testing::assert_close(open.rect().height(), tokens::H);
        let other = testing::node(&h, egui::Role::Button, "FalloutPrefs.ini");
        assert_eq!(other.accesskit_node().toggled(), Some(Toggled::False));
        testing::assert_close(other.rect().top() - open.rect().bottom(), FILE_GAP);
        assert_eq!(testing::text_colour(&h, "Fallout.ini"), Some(c.text));
        assert_eq!(testing::text_colour(&h, "FalloutPrefs.ini"), Some(c.muted));
        let raised = testing::rects(&h)
            .into_iter()
            .filter(|r| {
                r.fill == c.raise2
                    && r.corner_radius == egui::CornerRadius::from(tokens::BTN_R)
                    && (r.rect.width() - FILES_W).abs() < 0.1
            })
            .count();
        assert_eq!(raised, 1, "only the open file is raised");
        assert!(h.query_by_label(FROM_MODS).is_some());
        testing::node(&h, egui::Role::Button, "Stewie Tweaks.ini").click();
        h.run_steps(2);
        assert_eq!(h.state().file, "Stewie Tweaks.ini");
        assert_eq!(h.state().changes, 1);
        testing::node(&h, egui::Role::Button, "Stewie Tweaks.ini").click();
        h.run_steps(2);
        assert_eq!(h.state().changes, 1, "the open file again changes nothing");
    }

    #[test]
    fn without_mods_or_lines_the_lines_for_nothing_stand() {
        let c = colours();
        let mut page_state = start();
        page_state.mods.clear();
        page_state.sections.clear();
        page_state.ro = Some("Read only".to_owned());
        let mut h = testing::harness_state(page_state, page);
        h.run_steps(2);
        assert_eq!(
            testing::text_colour(&h, "No mod brings its own"),
            Some(c.muted)
        );
        assert_eq!(testing::text_colour(&h, "No line matches"), Some(c.muted));
        assert_eq!(testing::text_colour(&h, "Read only"), Some(c.muted));
        let search = h
            .get_by_role_and_label(egui::Role::SearchInput, SEARCH)
            .rect();
        let note = h.get_by_label("Read only").rect();
        assert!(note.left() > search.left());
        let files = h
            .get_by_role_and_label(egui::Role::Button, "Fallout.ini")
            .rect();
        assert!(search.left() >= files.left() + FILES_W + tokens::GAP_L);
    }

    #[test]
    fn the_search_field_holds_q() {
        let mut h = testing::harness_state(start(), page);
        h.get_by_role_and_label(egui::Role::SearchInput, SEARCH)
            .focus();
        h.run_steps(2);
        h.get_by_role_and_label(egui::Role::SearchInput, SEARCH)
            .type_text("fov");
        h.run_steps(2);
        assert_eq!(h.state().q, "fov");
        assert_eq!(h.state().changes, 1);
    }

    #[test]
    fn the_lines_stand_under_their_sections() {
        let c = colours();
        let mut h = testing::harness_state(start(), page);
        h.run_steps(3);
        let display = h.get_by_label("[Display]").rect();
        let general = h.get_by_label("[General]").rect();
        let fov = testing::node(&h, egui::Role::Label, "fDefaultFOV").rect();
        let size = testing::node(&h, egui::Role::Label, "iSize W").rect();
        let ai = testing::node(&h, egui::Role::Label, "bUseThreadedAI").rect();
        assert!(display.bottom() <= fov.top() && fov.bottom() <= size.top());
        assert!(size.bottom() <= general.top() && general.bottom() <= ai.top());
        assert_eq!(testing::text_colour(&h, "[Display]"), Some(c.muted));
        assert_eq!(testing::text_colour(&h, "fDefaultFOV"), Some(c.text));
        assert_eq!(
            testing::text_colour(&h, "iSize W"),
            Some(c.muted),
            "a fixed line"
        );
        assert_eq!(testing::text_colour(&h, "1920"), Some(c.muted));
        assert!(h.query_by_label("Edited here").is_some(), "the tag");
        assert!(testing::painted(&h, c.sel), "the line the user was sent to");
    }

    #[test]
    fn in_a_narrow_room_the_files_stand_over_the_lines_and_a_field_under_its_key() {
        let mut h = testing::harness_state(start(), |ui, state| {
            ui.allocate_ui(egui::vec2(NARROW - 200.0, 900.0), |ui| page(ui, state));
        });
        h.run_steps(3);
        let room = NARROW - 200.0;
        let file = testing::node(&h, egui::Role::Button, "Fallout.ini").rect();
        let search = h
            .get_by_role_and_label(egui::Role::SearchInput, SEARCH)
            .rect();
        let mods_file = testing::node(&h, egui::Role::Button, "Stewie Tweaks.ini").rect();
        assert!(file.width() > FILES_W, "the files take the room's width");
        assert!(search.top() >= mods_file.bottom(), "{search:?} {mods_file:?}");
        let key = testing::node(&h, egui::Role::Label, "fDefaultFOV").rect();
        let field = h
            .get_by_role_and_label(egui::Role::TextInput, "fDefaultFOV")
            .rect();
        assert!(field.top() >= key.bottom() - 1.0, "{field:?} {key:?}");
        assert!(field.right() <= file.left() + room + 1.0);
        let ai = h
            .get_by_role_and_label(egui::Role::TextInput, "bUseThreadedAI")
            .rect();
        assert!(ai.top() > field.bottom(), "the lines keep their order");
        h.get_by_role_and_label(egui::Role::TextInput, "fDefaultFOV")
            .focus();
        h.run_steps(2);
        h.get_by_role_and_label(egui::Role::TextInput, "fDefaultFOV")
            .type_text("0");
        h.run_steps(2);
        assert_eq!(h.state().edits.len(), 1, "a narrow field edits too");
        testing::node(&h, egui::Role::Button, "Go to Resolution").click();
        h.run_steps(2);
        assert_eq!(h.state().goes, ["resolution"]);
    }

    #[test]
    fn a_field_reports_edit_and_a_link_reports_go() {
        let mut h = testing::harness_state(start(), page);
        h.run_steps(3);
        h.get_by_role_and_label(egui::Role::TextInput, "fDefaultFOV")
            .focus();
        h.run_steps(2);
        h.get_by_role_and_label(egui::Role::TextInput, "fDefaultFOV")
            .type_text("0");
        h.run_steps(2);
        let edits = &h.state().edits;
        assert_eq!(edits.len(), 1);
        assert_eq!(edits[0].0, "fov");
        assert!(edits[0].1.contains('0') && edits[0].1 != "75", "{edits:?}");
        testing::node(&h, egui::Role::Button, "Go to Resolution").click();
        h.run_steps(2);
        assert_eq!(h.state().goes, ["resolution"]);
        assert_eq!(h.state().changes, 0, "neither moves a model");
    }

    #[test]
    fn a_line_with_a_key_has_that_id_and_the_others_their_own() {
        let mut h = testing::harness_state(start(), page);
        h.run_steps(3);
        h.ctx
            .memory_mut(|m| m.request_focus(egui::Id::unique("ai-key")));
        h.run_steps(2);
        assert!(
            h.get_by_role_and_label(egui::Role::TextInput, "bUseThreadedAI")
                .is_focused()
        );
        h.ctx.memory_mut(|m| m.request_focus(Ini::field_id("fov")));
        h.run_steps(2);
        assert!(
            h.get_by_role_and_label(egui::Role::TextInput, "fDefaultFOV")
                .is_focused()
        );
        assert_ne!(Ini::field_id("fov"), Ini::field_id("res"));
    }

    #[test]
    fn the_demo_draws_and_its_search_filters() {
        let mut h = testing::harness(demo);
        h.run_steps(3);
        assert!(h.query_by_label("[General]").is_some());
        h.get_by_role_and_label(egui::Role::SearchInput, SEARCH)
            .focus();
        h.run_steps(2);
        h.get_by_role_and_label(egui::Role::SearchInput, SEARCH)
            .type_text("zzz");
        h.run_steps(3);
        assert!(h.query_by_label(DEMO_EMPTY).is_some());
        testing::node(&h, egui::Role::Button, "Stewie Tweaks.ini").click();
        h.run_steps(3);
        assert!(h.query_by_label(DEMO_RO).is_some());
    }
}
