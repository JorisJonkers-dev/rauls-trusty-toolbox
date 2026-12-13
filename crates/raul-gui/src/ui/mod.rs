// SPDX-License-Identifier: GPL-3.0-only
//! The component set of the design demo (`docs/design/demo-vue/src/ui`) on egui: each `Ui*.vue` is the 1:1 model
//! of one component here, and the pages are built from these alone.
//!
//! # Conventions
//!
//! **File and name.** `UiStatTiles.vue` is `ui/stat_tiles.rs` and its struct is `StatTiles`. One file per
//! component; a port touches that file and no other. Import a component from its own module
//! (`ui::button::Button`); nothing is re-exported here. A new source file starts with the SPDX line and a `//!`
//! line naming the Vue file.
//!
//! **Props.** The component is a `#[must_use]` struct. Required props are the arguments of `new`, in the demo's
//! order; every optional prop is a builder method with the prop's name in snake case (`iconSize` is `icon_size`)
//! and the demo's default. A boolean prop takes a `bool` (`.sm(true)`). A prop with a fixed set of strings is an
//! enum in the component's file (`kind="primary"` is `Kind::Primary`); an icon is a [`types::IconName`]; a tone
//! is a [`types::Tone`]. A `v-model` is a `&mut` argument of `new`. The focus key `k` is an `egui::Id`. Hooks of
//! the demo's legacy script (`act`, `arg`, `data-*`) are not ported.
//!
//! **Slots.** The default slot is a closure, the last argument of `show`; when it is optional there are
//! `show(ui)` and `show_with(ui, slot)`. A named slot is a builder method of that name taking a closure
//! (`.trail(|ui| ...)`).
//!
//! **Events.** `show` returns the `egui::Response` of the control: `clicked()` is `@click`, `changed()` is a
//! `v-model` update. A component that emits events of its own returns a struct named after it (`MenuOutput`)
//! with `response` and one field per event.
//!
//! **Tokens.** Every colour, size, radius, gap, shadow and font comes from [`tokens`]: `tokens::colors(ui)` for
//! the colours, the constants (`tokens::BTN_H`, `tokens::R_ROW`, `tokens::GAP_M`) for sizes, `tokens::regular`,
//! `medium`, `semibold`, `bold` and `mono` for fonts in CSS px (`tokens::rem(0.84)` for a `rem` size), `tokens::motion(ui)` for
//! timings (reduced motion is already in them). A size the demo writes as a bare number in a component's
//! `<style>` is a `pub const` in the component's file. A disabled control is drawn with `tokens::faded` at
//! `tokens::DISABLED`; high contrast (`colors.high_contrast`) adds the demo's 1 px `line` border.
//!
//! **Place and area.** A parent that the demo gives `providePlace` wraps its slot in
//! `context::in_place(ui, Place::Row, |ui| ...)`; a component reads `context::place(ui)` and
//! `context::area(ui)` and turns them into a variant of its own. Other `provide`/`inject` pairs use
//! [`context::provide`] and [`context::inject`]; the row grid is [`grid`]. What a component remembers between
//! frames goes through [`state`], keyed by its response id.
//!
//! **Accessibility.** Every control reports `widget_info` with the demo's role, label and state (`aria-*`
//! through `ctx.accesskit_node_builder`); a `title` is `on_hover_text`. Decoration reports nothing.
//!
//! **Strings.** Text a component brings itself, and the sample text of its demo, are declared with
//! `crate::texts!` in its file, written as in a sentence, never a command line.
//!
//! **Demo.** Each file has `pub fn demo(ui: &mut egui::Ui)` showing its variants and states, as the demo's
//! gallery does; it keeps its sample state with [`state::with`]. [`COMPONENTS`] already lists every component, so
//! the gallery (`cargo run --example ui_gallery`, `examples/ui_gallery/`) picks a port up without any other file changing.
//!
//! **Tests.** In the component's own file, in `#[cfg(test)] mod tests`, with the helpers of `ui::testing`
//! (`harness`, `harness_state`, `harness_in`, `probe`, `node`, `rects`, `text_colour`, `text_font`, `assert_close`): behaviour
//! and the accessibility tree (label, role, state, a click reaches the page, disabled does not fire, sizes equal
//! the tokens), never pixels or screenshots. An animated component never settles: step with `run_steps`. Every
//! variant is covered; the floor is 90 % of the lines.
//!
//! ```
//! use eframe::egui;
//! use raul_gui::ui::button::{Button, Kind, Verb};
//! use raul_gui::ui::context::{self, Place};
//! use raul_gui::ui::icon::Icon;
//! use raul_gui::ui::types::{IconName, Tone};
//!
//! fn row(ui: &mut egui::Ui, busy: bool) -> bool {
//!     Icon::new(IconName::Ok).size(16.0).tone(Tone::Ok).show(ui);
//!     // <UiButton verb="install" kind="primary" sm :busy="busy" @click="..." /> inside a list row
//!     context::in_place(ui, Place::Row, |ui| {
//!         Button::new()
//!             .verb(Verb::Install)
//!             .kind(Kind::Primary)
//!             .sm(true)
//!             .busy(busy)
//!             .show(ui)
//!             .clicked()
//!     })
//! }
//! ```
//!
//! The lints below are allowed for the whole set: a component has as many boolean props as the demo's, layout
//! arithmetic casts between number types, and sizes are compared with the tokens they were set from.

#![allow(
    clippy::struct_excessive_bools,
    clippy::fn_params_excessive_bools,
    clippy::too_many_lines,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::float_cmp,
    // a prop keeps the demo's name (`sub`, `text`, `n`), a slot is a boxed closure, and a test says a list is empty
    clippy::should_implement_trait,
    clippy::struct_field_names,
    clippy::type_complexity,
    clippy::similar_names,
    clippy::needless_pass_by_value,
    clippy::assert_is_empty
)]

use eframe::egui;

pub mod context;
pub mod grid;
pub mod state;
#[cfg(test)]
pub(crate) mod testing;
pub mod tokens;
pub mod types;

crate::texts!(TEXTS {
    NOT_PORTED = "Not ported yet";
});

/// One component of the set, as the gallery lists it.
#[derive(Debug, Clone, Copy)]
pub struct Component {
    /// The name of the demo's component (`UiButton`).
    pub name: &'static str,
    /// The name of its module here (`button`).
    pub module: &'static str,
    /// Draws its variants and states.
    pub demo: fn(&mut egui::Ui),
}

/// Declares every component's module and lists them in [`COMPONENTS`]: the one place a component is named.
macro_rules! components {
    ($($module:ident => $name:literal,)*) => {
        $(pub mod $module;)*

        /// Every component of the set, in the demo's order.
        pub const COMPONENTS: &[Component] = &[
            $(Component { name: $name, module: stringify!($module), demo: $module::demo },)*
        ];
    };
}

components! {
    action_bar => "UiActionBar",
    add_row => "UiAddRow",
    avatar => "UiAvatar",
    bar => "UiBar",
    bar_chart => "UiBarChart",
    big_picture => "UiBigPicture",
    button => "UiButton",
    cat_card => "UiCatCard",
    cat_grid => "UiCatGrid",
    changelog => "UiChangelog",
    chart => "UiChart",
    checkbox => "UiCheckbox",
    chip => "UiChip",
    chip_strip => "UiChipStrip",
    choice => "UiChoice",
    columns => "UiColumns",
    detail => "UiDetail",
    dialog => "UiDialog",
    dot => "UiDot",
    download_run => "UiDownloadRun",
    drag_ghost => "UiDragGhost",
    drop_line => "UiDropLine",
    empty => "UiEmpty",
    field => "UiField",
    filter_bar => "UiFilterBar",
    find_bar => "UiFindBar",
    float => "UiFloat",
    folder => "UiFolder",
    footer => "UiFooter",
    group => "UiGroup",
    hero => "UiHero",
    hit => "UiHit",
    icon => "UiIcon",
    ini => "UiIni",
    job_card => "UiJobCard",
    job_list => "UiJobList",
    kbd => "UiKbd",
    kv => "UiKv",
    link => "UiLink",
    lod_hero => "UiLodHero",
    log => "UiLog",
    log_box => "UiLogBox",
    menu => "UiMenu",
    more => "UiMore",
    next_button => "UiNextButton",
    notice => "UiNotice",
    option => "UiOption",
    page => "UiPage",
    page_bar => "UiPageBar",
    pager => "UiPager",
    pair => "UiPair",
    palette => "UiPalette",
    panel => "UiPanel",
    path => "UiPath",
    pick_list => "UiPickList",
    picture => "UiPicture",
    question => "UiQuestion",
    route_maps => "UiRouteMaps",
    row => "UiRow",
    rows => "UiRows",
    run_split => "UiRunSplit",
    search => "UiSearch",
    section => "UiSection",
    seg => "UiSeg",
    select => "UiSelect",
    set_gap => "UiSetGap",
    set_row => "UiSetRow",
    set_section => "UiSetSection",
    settings => "UiSettings",
    setup_layout => "UiSetupLayout",
    sidebar => "UiSidebar",
    site => "UiSite",
    slider => "UiSlider",
    split => "UiSplit",
    stat_tiles => "UiStatTiles",
    state_hero => "UiStateHero",
    status => "UiStatus",
    step_nav => "UiStepNav",
    step_progress => "UiStepProgress",
    stepper => "UiStepper",
    switch => "UiSwitch",
    tabs => "UiTabs",
    tag => "UiTag",
    task_card => "UiTaskCard",
    task_cards => "UiTaskCards",
    text => "UiText",
    time_bar => "UiTimeBar",
    tip => "UiTip",
    tip_layer => "UiTipLayer",
    toast => "UiToast",
    toasts => "UiToasts",
    toggle => "UiToggle",
    toolbar => "UiToolbar",
    top_bar => "UiTopBar",
    welcome_mark => "UiWelcomeMark",
    window => "UiWindow",
    wiz_nav => "UiWizNav",
    zoom => "UiZoom",
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui_kittest::kittest::{By, NodeT, Queryable};

    #[test]
    fn every_component_of_the_demo_is_listed_once() {
        assert_eq!(COMPONENTS.len(), 98);
        let mut names: Vec<&str> = COMPONENTS.iter().map(|c| c.name).collect();
        assert!(names.iter().all(|n| n.starts_with("Ui")));
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 98);
        let button = COMPONENTS.iter().find(|c| c.name == "UiButton");
        assert_eq!(button.map(|c| c.module), Some("button"));
        let tiles = COMPONENTS.iter().find(|c| c.name == "UiStatTiles");
        assert_eq!(tiles.map(|c| c.module), Some("stat_tiles"));
    }

    /// Whether `text` reads as a command line (UI-RULES G6), as `tests/no_command_text.rs` asks of the pages.
    fn is_command_line(text: &str) -> bool {
        let mut words = text.split_whitespace();
        let first = words.next().unwrap_or_default();
        let second = words.next().unwrap_or_default();
        (matches!(first, "raul" | "nvmod")
            && second.chars().next().is_some_and(char::is_alphabetic)
            && second.chars().all(|c| c.is_ascii_lowercase() || c == '-'))
            || text.split_whitespace().any(|w| w.starts_with("--"))
    }

    #[test]
    fn every_demo_draws_and_shows_no_command_line() {
        assert!(is_command_line("raul mods list") && is_command_line("x --json"));
        assert!(!is_command_line("Install the mod"));
        for component in COMPONENTS {
            let mut h = testing::harness(component.demo);
            h.run_steps(3);
            for node in h.root().query_all(By::new()) {
                let node = node.accesskit_node();
                for text in [node.label(), node.value()].into_iter().flatten() {
                    assert!(!is_command_line(&text), "{}: {text}", component.name);
                }
            }
        }
    }
}
