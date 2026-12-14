// SPDX-License-Identifier: GPL-3.0-only
//! Draws the Benchmarks page from its [`Snapshot`](super::view::Snapshot) with the `ui` components (`BenchPage.vue`) and
//! answers with [`Act`]s. It holds no state of the page's own: a component that edits a value in place gets a copy of
//! it, and what the copy became is reported as an act.

use super::view::{
    Act, BarView, Body, Card, Content, Field, HistoryView, OverviewView, Pick, ResultView,
    RunningView, SORT_AVG, SORT_DATE, SORT_NAME, SettingsView, Tab, anisotropy_name, cap_options,
    look_name, size_options, whole, window_mode_name, with_cap, with_size,
};
use super::{
    BENCHMARK_RUNNING, CHART_LABEL, COL_DATE, COL_FPS, COL_LOW, COL_PROFILE, COULD_NOT_BENCH,
    LABEL_SETTINGS, MENU_TITLE, NO_BENCHMARK, NO_ROUTES, NO_RUNS, OPEN_GAME_SETTINGS,
    RUN_BENCHMARK, SECTION_AVERAGE, SECTION_ROUTES, SETTINGS_CUSTOM, SETTINGS_SAME,
    SETTINGS_SECTION, TILE_LATEST, UPSCALING_FSR, UPSCALING_OFF,
};
use crate::pages::mods_test::CANCEL_RUN;
use crate::ui::button::{Button, Kind as ButtonKind};
use crate::ui::chart::Chart;
use crate::ui::columns::{Column, Columns, Key};
use crate::ui::empty::Empty;
use crate::ui::grid::{Part, RowParts, Track};
use crate::ui::job_card::JobCard;
use crate::ui::link::Link;
use crate::ui::notice::{Kind as NoticeKind, Notice};
use crate::ui::page_bar::PageBar;
use crate::ui::pager::Pager;
use crate::ui::route_maps::RouteMaps;
use crate::ui::row::Row;
use crate::ui::rows::Rows;
use crate::ui::run_split::RunSplit;
use crate::ui::section::Section;
use crate::ui::seg::{Opt, Seg};
use crate::ui::select::Select;
use crate::ui::set_row::SetRow;
use crate::ui::set_section::SetSection;
use crate::ui::settings::Settings;
use crate::ui::slider::Slider;
use crate::ui::stat_tiles::StatTiles;
use crate::ui::switch::Switch;
use crate::ui::tabs::Tab as TabItem;
use crate::ui::tag::Tag;
use crate::ui::text::{Spacing, Text};
use crate::ui::types::{IconName, Tone};
use eframe::egui;
use raul_core::game_settings::{Look, Values, Window};
use raul_ui_model::pages::game_settings as model;

/// What the person did in the page this frame: the slots of a component all push here, so it is shared, not borrowed.
#[derive(Debug, Default)]
pub struct Acts(std::cell::RefCell<Vec<Act>>);

impl Acts {
    /// Records one act.
    pub fn push(&self, act: Act) {
        self.0.borrow_mut().push(act);
    }

    /// Every act recorded, in order.
    pub fn take(&self) -> Vec<Act> {
        std::mem::take(&mut self.0.borrow_mut())
    }
}

/// The width of the page under which the history leaves out its tags and narrows its columns.
pub const NARROW_LIST: f32 = 560.0;

// ---------------------------------------------------------------------------------------------------------------
// The bar

/// The page bar: title, tabs, and Run (or Cancel while a run goes on).
pub fn bar(ui: &mut egui::Ui, bar: &BarView, acts: &Acts) {
    let tabs: Vec<TabItem> = Tab::ALL
        .iter()
        .map(|t| TabItem::new(t.id(), t.label()))
        .collect();
    let mut cur = Some(bar.tab.id().to_owned());
    let mut run = false;
    let mut cancel = false;
    let mut picked = None;
    PageBar::new(crate::catalogue::PAGE_BENCHMARKS)
        .icon(IconName::Bolt)
        .tabs(&tabs, &mut cur)
        .actions(|ui| {
            if bar.running {
                cancel = Button::new()
                    .kind(ButtonKind::Ghost)
                    .icon(IconName::Stop)
                    .label(CANCEL_RUN)
                    .show(ui)
                    .clicked();
                return;
            }
            let out = RunSplit::new(&bar.run.items)
                .label(RUN_BENCHMARK)
                .icon(IconName::Play)
                .title(bar.run.title.clone())
                .menu_title(MENU_TITLE)
                .dis(bar.run.dis)
                .show(ui);
            run = out.run;
            picked = out.pick;
        })
        .show(ui);
    if run {
        acts.push(Act::Run);
    }
    if cancel {
        acts.push(Act::Cancel);
    }
    if let Some(pick) = picked
        .and_then(|at| bar.run.picks.get(at))
        .copied()
        .flatten()
    {
        acts.push(Act::Pick(pick));
    }
    if let Some(tab) = cur.as_deref().and_then(Tab::of)
        && tab != bar.tab
    {
        acts.push(Act::Tab(tab));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The body

/// The body of the page: the tab shown.
pub fn body(ui: &mut egui::Ui, body: &Body, acts: &Acts) {
    match body {
        Body::Overview(view) => overview(ui, view),
        Body::History(view) => history(ui, view, acts),
        Body::Settings(view) => settings(ui, view, acts),
        Body::Routes(routes) => {
            if routes.is_empty() {
                Empty::new(NO_ROUTES).show(ui);
            } else {
                Section::new().title(SECTION_ROUTES).show(ui, |ui| {
                    RouteMaps::new(routes, SECTION_ROUTES).show(ui);
                });
            }
        }
    }
}

fn overview(ui: &mut egui::Ui, view: &OverviewView) {
    // Every part that comes and goes is a scope of its own: egui numbers the widgets of a `Ui` as they are added, so a
    // part that leaves would renumber every part after it.
    ui.push_id("benchmarks-error", |ui| {
        if let Some(why) = &view.error {
            Notice::new(NoticeKind::Err, COULD_NOT_BENCH)
                .inline(true)
                .details_with(|ui| {
                    Text::new().text(why.clone()).show(ui);
                })
                .show(ui);
        }
    });
    match &view.content {
        Content::Running(run) => running(ui, run),
        Content::Result(result) => result_body(ui, result),
        Content::Empty => {
            Empty::new(NO_BENCHMARK).show(ui);
        }
    }
}

fn running(ui: &mut egui::Ui, run: &RunningView) {
    let mut card = JobCard::new(BENCHMARK_RUNNING, run.bar.clone()).kind(IconName::Bolt);
    if let Some(live) = &run.live {
        card = card.note(live.clone());
    }
    card.show(ui);
}

fn result_body(ui: &mut egui::Ui, result: &ResultView) {
    StatTiles::new(&result.tiles).show(ui);
    Section::new()
        .title(SECTION_AVERAGE)
        .card(true)
        .show(ui, |ui| {
            Chart::new(&result.runs, CHART_LABEL)
                .marks(&result.marks)
                .show(ui);
        });
    for line in [&result.settings, &result.capped].into_iter().flatten() {
        Text::new()
            .text(line.clone())
            .spacing(Spacing::Note)
            .show(ui);
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The history

/// The grid of the history: the date, the name with its tags, the average and the 1 % low.
pub fn run_parts(narrow: bool) -> RowParts {
    if narrow {
        RowParts {
            lead: Some(Track::Px(64.0)),
            meta: vec![Track::Px(44.0), Track::Px(52.0)],
            ..RowParts::default()
        }
    } else {
        RowParts {
            lead: Some(Track::Px(90.0)),
            tags: Some(Track::Px(80.0)),
            // Wide enough for the header "Average fps" with its arrows.
            meta: vec![Track::Px(104.0), Track::Px(72.0)],
            ..RowParts::default()
        }
    }
}

fn history(ui: &mut egui::Ui, view: &HistoryView, acts: &Acts) {
    if view.total == 0 {
        Empty::new(NO_RUNS).show(ui);
        return;
    }
    let narrow = ui.available_width() < NARROW_LIST;
    let parts = run_parts(narrow);
    let cols = [
        (Key::Part(Part::Lead), Column::new(COL_DATE).sort(SORT_DATE)),
        (
            Key::Part(Part::Name),
            Column::new(COL_PROFILE).sort(SORT_NAME),
        ),
        (Key::Meta(0), Column::new(COL_FPS).sort(SORT_AVG)),
        (Key::Meta(1), Column::new(COL_LOW)),
    ];
    let mut list = view.list.clone();
    Columns::new(&cols, &mut list).parts(parts.clone()).show(ui);
    if list != view.list {
        acts.push(Act::Sort(list));
    }
    Rows::new().show(ui, |ui| {
        let end = view.rows.len().saturating_sub(1);
        for (at, row) in view.rows.iter().enumerate() {
            let sub = match (&row.sub, row.latest && narrow) {
                (Some(sub), true) => Some(format!("{TILE_LATEST} \u{b7} {sub}")),
                (None, true) => Some(TILE_LATEST.to_owned()),
                (sub, false) => sub.clone(),
            };
            let mut item = Row::new()
                .parts(parts.clone())
                .lead_text(true)
                .name(row.name.clone())
                .meta([row.avg.clone(), row.low.clone()])
                .last(at == end)
                .lead_slot(|ui| {
                    ui.label(row.date.clone());
                });
            if let Some(sub) = sub {
                item = item.sub(sub);
            }
            if !narrow {
                item = item.tags_slot(|ui| {
                    if row.latest {
                        Tag::new(TILE_LATEST).tone(Tone::Acc).show(ui);
                    }
                });
            }
            item.show(ui);
        }
    });
    let (mut page, mut size) = (view.page, view.size);
    Pager::new(&mut page, &mut size, view.total).show(ui);
    if (page, size) != (view.page, view.size) {
        acts.push(Act::Page(page, size));
    }
}

// ---------------------------------------------------------------------------------------------------------------
// The settings

fn settings(ui: &mut egui::Ui, view: &SettingsView, acts: &Acts) {
    Settings::new().show(ui, |ui| {
        SetSection::new(SETTINGS_SECTION).show(ui, |ui| {
            let mut value = if view.custom { "custom" } else { "same" }.to_owned();
            let mut open = false;
            SetRow::new(LABEL_SETTINGS)
                .help(view.help.clone())
                .show_with(ui, |ui| {
                    Seg::new(
                        &mut value,
                        [
                            Opt::new("same", SETTINGS_SAME),
                            Opt::new("custom", SETTINGS_CUSTOM),
                        ],
                        SETTINGS_SECTION,
                    )
                    .show(ui);
                    open = Link::new(OPEN_GAME_SETTINGS).show(ui).clicked();
                });
            if (value == "custom") != view.custom {
                acts.push(Act::Pick(Pick::Custom(value == "custom")));
            }
            if open {
                acts.push(Act::OpenGameSettings);
            }
        });
        for card in Card::ALL {
            SetSection::new(card.title()).show(ui, |ui| {
                let fields = card.fields();
                for (at, field) in fields.iter().enumerate() {
                    ui.push_id(("benchmarks-field", card.title(), at), |ui| {
                        field_row(ui, *field, view, acts, at + 1 == fields.len());
                    });
                }
            });
        }
    });
}

/// One option: its label and its control, which is disabled while the run takes the game settings.
fn field_row(ui: &mut egui::Ui, field: Field, view: &SettingsView, acts: &Acts, last: bool) {
    let mut row = SetRow::new(field.label()).last(last);
    if let Some(help) = field.help() {
        row = row.help(help);
    }
    let mut next = view.values.clone();
    row.show_with(ui, |ui| {
        ui.add_enabled_ui(view.custom, |ui| control(ui, field, &mut next));
    });
    if next != view.values {
        acts.push(Act::Edit(next));
    }
}

/// A switch over `on`, named `label`.
fn switch(ui: &mut egui::Ui, on: &mut bool, label: &str) {
    Switch::new(on, label).show(ui);
}

/// A segmented control over the index `at` of `names`, named `label`; the index it was left at.
fn choose(ui: &mut egui::Ui, at: usize, names: &[String], label: &str) -> usize {
    let mut value = at.to_string();
    let opts = names
        .iter()
        .enumerate()
        .map(|(i, name)| Opt::new(i.to_string(), name.clone()));
    Seg::new(&mut value, opts, label).show(ui);
    value.parse().unwrap_or(at)
}

/// A drop-down over `names` with the current one `now`, named `label`; the one it was left at.
fn pick_from(ui: &mut egui::Ui, now: String, names: Vec<String>, label: &str) -> String {
    let mut value = now;
    Select::new(&mut value, names, label).show(ui);
    value
}

/// The slider over `value` from `min` to `max`.
fn slide(
    ui: &mut egui::Ui,
    value: f64,
    (min, max, step): (f64, f64, f64),
    unit: &str,
    label: &str,
) -> f64 {
    let mut v = value;
    Slider::new(&mut v, min, max, label)
        .step(step)
        .unit(unit)
        .show(ui);
    v
}

/// The control of `field`, drawn over `next`, which it edits.
#[allow(clippy::too_many_lines)] // one arm for each of the options of the game
fn control(ui: &mut egui::Ui, field: Field, next: &mut Values) {
    let label = field.label();
    match field {
        Field::Display => {
            let mut shown = model::PRIMARY.to_owned();
            Select::new(&mut shown, [model::PRIMARY], label)
                .dis(true)
                .show(ui);
        }
        Field::Resolution => {
            let now = model::size_text(next.width, next.height);
            let chosen = pick_from(ui, now.clone(), size_options(next), label);
            if chosen != now {
                *next = with_size(next, &chosen);
            }
        }
        Field::Window => {
            let modes = [Window::Fullscreen, Window::Borderless, Window::Windowed];
            let names: Vec<String> = modes
                .iter()
                .map(|m| window_mode_name(*m).to_owned())
                .collect();
            let at = modes.iter().position(|m| *m == next.window).unwrap_or(0);
            next.window = modes[choose(ui, at, &names, label).min(modes.len() - 1)];
        }
        Field::FrameCap => {
            let caps = cap_options(next);
            let now = model::cap_text(next.frame_cap);
            let names: Vec<String> = caps.iter().map(|(_, t)| t.clone()).collect();
            let chosen = pick_from(ui, now.clone(), names, label);
            if chosen != now {
                *next = with_cap(next, &chosen);
            }
        }
        Field::Vsync => switch(ui, &mut next.vsync, label),
        Field::Upscaling => {
            let names = [UPSCALING_OFF.to_owned(), UPSCALING_FSR.to_owned()];
            next.upscaling = choose(ui, usize::from(next.upscaling), &names, label) == 1;
        }
        Field::Look => {
            let names = [look_name(Look::Original), look_name(Look::Modern)].map(str::to_owned);
            let at = choose(ui, usize::from(next.look == Look::Modern), &names, label);
            next.look = if at == 1 {
                Look::Modern
            } else {
                Look::Original
            };
        }
        Field::Shadow => {
            let names: Vec<String> = std::iter::once(String::new())
                .chain(model::SHADOW_STEPS.map(|s| model::shadow_name(s).to_owned()))
                .collect();
            let mut v = f64::from(next.shadow);
            let (lo, hi) = (
                f64::from(*model::SHADOW_STEPS.start()),
                f64::from(*model::SHADOW_STEPS.end()),
            );
            Slider::new(&mut v, lo, hi, label).names(names).show(ui);
            next.shadow = u8::try_from(whole(v)).unwrap_or(next.shadow);
        }
        Field::Anisotropy => {
            let names: Vec<String> = model::ANISOTROPY.map(anisotropy_name).to_vec();
            let at = model::ANISOTROPY
                .iter()
                .position(|a| *a == next.anisotropy)
                .unwrap_or(2);
            let chosen = choose(ui, at, &names, label);
            next.anisotropy = model::ANISOTROPY[chosen.min(model::ANISOTROPY.len() - 1)];
        }
        Field::Fov => {
            next.fov = whole(slide(
                ui,
                f64::from(next.fov),
                (60.0, 110.0, 1.0),
                "\u{b0}",
                label,
            ));
        }
        Field::Subtitles => switch(ui, &mut next.subtitles, label),
        Field::Volume => {
            next.volume = whole(slide(
                ui,
                f64::from(next.volume),
                (0.0, 100.0, 1.0),
                " %",
                label,
            ));
        }
        Field::Music => switch(ui, &mut next.music, label),
        Field::Sensitivity => {
            let (lo, hi) = (
                *model::SENSITIVITY_RANGE.start(),
                *model::SENSITIVITY_RANGE.end(),
            );
            let v = slide(ui, next.sensitivity, (lo, hi, 0.1), "", label);
            if (v - next.sensitivity).abs() > 1e-9 {
                next.sensitivity = (v * 10.0).round() / 10.0;
            }
        }
        Field::Accel => switch(ui, &mut next.accel, label),
        Field::Vertical => switch(ui, &mut next.vertical_match, label),
        Field::Invert => switch(ui, &mut next.invert_y, label),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    /// Every control of the settings tab over one set of values, as the tab draws them.
    fn controls(values: Values) -> Harness<'static, Values> {
        testing::harness_state(values, |ui, values| {
            for card in Card::ALL {
                for (at, field) in card.fields().iter().enumerate() {
                    ui.push_id((card.title(), at), |ui| {
                        let mut next = values.clone();
                        control(ui, *field, &mut next);
                        *values = next;
                    });
                }
            }
        })
    }

    fn click(h: &mut Harness<'static, Values>, role: egui::Role, label: &str) {
        h.get_by_role_and_label(role, label).click();
        h.run_steps(3);
    }

    #[test]
    fn a_switch_flips_its_option() {
        let mut h = controls(Values::default());
        let before = h.state().clone();
        for label in [
            "V-sync",
            "Subtitles",
            "Music",
            "Mouse acceleration",
            "Vertical = horizontal",
            "Invert mouse Y",
        ] {
            click(&mut h, egui::Role::Switch, label);
        }
        let now = h.state();
        assert_eq!(now.vsync, !before.vsync);
        assert_eq!(now.subtitles, !before.subtitles);
        assert_eq!(now.music, !before.music);
        assert_eq!(now.accel, !before.accel);
        assert_eq!(now.vertical_match, !before.vertical_match);
        assert_eq!(now.invert_y, !before.invert_y);
    }

    #[test]
    fn a_choice_sets_its_option() {
        let mut h = controls(Values::default());
        click(&mut h, egui::Role::Button, "Windowed");
        assert_eq!(h.state().window, Window::Windowed);
        click(&mut h, egui::Role::Button, "FSR");
        assert!(h.state().upscaling);
        // The first "Off" is the upscaler's, the second the texture filtering's.
        h.get_all_by_role_and_label(egui::Role::Button, "Off")
            .next()
            .unwrap()
            .click();
        h.run_steps(3);
        assert!(!h.state().upscaling);
        h.get_all_by_role_and_label(egui::Role::Button, "Off")
            .nth(1)
            .unwrap()
            .click();
        h.run_steps(3);
        assert_eq!(h.state().anisotropy, 1);
        click(&mut h, egui::Role::Button, "Modern");
        assert_eq!(h.state().look, Look::Modern);
        click(&mut h, egui::Role::Button, "Original");
        assert_eq!(h.state().look, Look::Original);
        click(&mut h, egui::Role::Button, "16x");
        assert_eq!(h.state().anisotropy, 16);
    }

    #[test]
    fn a_slider_steps_its_option_with_the_keys() {
        let mut h = controls(Values::default());
        for (label, key) in [
            ("Field of view", egui::Key::ArrowRight),
            ("Master volume", egui::Key::ArrowLeft),
            ("Shadow distance", egui::Key::ArrowRight),
            ("Mouse sensitivity", egui::Key::ArrowRight),
        ] {
            h.get_by_role_and_label(egui::Role::Slider, label).focus();
            h.run_steps(2);
            h.key_press(key);
            h.run_steps(3);
        }
        let now = h.state();
        let was = Values::default();
        assert_eq!(now.fov, was.fov + 1);
        assert_eq!(now.volume, was.volume - 1);
        assert_eq!(now.shadow, was.shadow + 1);
        assert!(now.sensitivity > was.sensitivity);
    }

    #[test]
    fn a_list_sets_the_size_and_the_frame_rate_limit() {
        let mut h = controls(Values::default());
        click(&mut h, egui::Role::ComboBox, "Resolution");
        click(
            &mut h,
            egui::Role::ListBoxOption,
            &model::size_text(2560, 1440),
        );
        assert_eq!((h.state().width, h.state().height), (2560, 1440));
        click(&mut h, egui::Role::ComboBox, "Frame rate limit");
        click(&mut h, egui::Role::ListBoxOption, &model::cap_text(120));
        assert_eq!(h.state().frame_cap, 120);
        click(&mut h, egui::Role::ComboBox, "Frame rate limit");
        click(&mut h, egui::Role::ListBoxOption, &model::cap_text(0));
        assert_eq!(h.state().frame_cap, 0);
    }

    #[test]
    fn the_display_is_one_choice_and_cannot_be_changed() {
        let h = controls(Values::default());
        let display = h.get_by_role_and_label(egui::Role::ComboBox, "Display");
        assert!(egui_kittest::kittest::NodeT::accesskit_node(&display).is_disabled());
    }
}
