// SPDX-License-Identifier: GPL-3.0-only
//! The gallery's "Shell and pages" section: the window's frame (`raul_gui::shell`) around each page fixture
//! (`raul_gui::pages::fixtures`, the states the page tests run), drawn at a window size, without an Instance or a
//! game. It comes first with the shell's own states (the wizard, the main state, a job running, the smallest window),
//! then every page in every state its fixtures give. A ported page's fixtures appear here with no change to this file.
//!
//! The shell is drawn in a box of the window's size inside the gallery. Toasts, menus and dialogs place themselves
//! against the gallery's whole window, not that box.

use eframe::egui;
use raul_gui::jobs::Jobs;
use raul_gui::pages;
use raul_gui::shell::App;
use raul_ui_service::{Exec, Output};
use std::sync::Arc;

/// The app's usual window.
pub const WINDOW: [f32; 2] = [1280.0, 720.0];
/// The smallest window the app is asked to work in (`MIN_WINDOW` in `raul_gui`).
pub const SMALLEST: [f32; 2] = [402.0, 480.0];

/// One entry of the section: a page fixture at a window size.
pub struct Entry {
    /// The name in the gallery's list.
    pub label: String,
    /// The fixture's page, by its view's slug.
    pub view: String,
    /// The fixture's name.
    pub state: &'static str,
    /// The window it is drawn in.
    pub size: [f32; 2],
}

/// The shell's own states, as the fixture of the page that shows each.
const SHELL_STATES: [(&str, &str, &str, [f32; 2]); 4] = [
    ("The wizard", "setup", "welcome", WINDOW),
    ("The main state", "home", "ready", WINDOW),
    ("A job running", "lod", "generating", WINDOW),
    ("The smallest window", "home", "ready", SMALLEST),
];

/// The section's entries: the shell's states, then every page fixture in the usual window.
pub fn entries() -> Vec<Entry> {
    let shell = SHELL_STATES
        .iter()
        .map(|&(label, view, state, size)| Entry {
            label: label.to_owned(),
            view: view.to_owned(),
            state,
            size,
        });
    let pages = pages::fixtures().into_iter().map(|f| {
        let view = f.page.view().slug().to_owned();
        Entry {
            label: format!("{view}: {}", f.name),
            view,
            state: f.name,
            size: WINDOW,
        }
    });
    shell.chain(pages).collect()
}

/// Answers every command with nothing: the gallery runs no tool.
struct Quiet;

impl Exec for Quiet {
    fn run(&self, _args: &[String]) -> Result<Output, String> {
        Ok(Output {
            code: Some(0),
            stdout: "{}".into(),
            stderr: String::new(),
        })
    }
}

/// The shell showing `entry`'s fixture. Its data folder is a folder of its own under the system's temporary
/// folder, so nothing reaches the person's data folder or Instance.
///
/// # Panics
/// When no fixture has the entry's page and name.
pub fn app(entry: &Entry) -> App {
    let fixture = pages::fixtures()
        .into_iter()
        .find(|f| f.page.view().slug() == entry.view && f.name == entry.state)
        .unwrap_or_else(|| panic!("no fixture {}-{}", entry.view, entry.state));
    let data = std::env::temp_dir().join(format!("raul-gallery-{}", std::process::id()));
    let jobs = Jobs::new(Arc::new(Quiet))
        .with_data_folder(data)
        .scripted(&[
            "config-list",
            "config-get",
            "config-set",
            "config-unset",
            "update-check",
            "update-status",
            "update-download",
            "update-install",
            "update-rollback",
            "game-show",
            "game-set",
        ]);
    App::fixture(fixture, jobs)
}

/// Draws `app` in a window of `size` at the top left of `ui`, with a line round the window's edge.
pub fn draw(ui: &mut egui::Ui, app: &mut App, size: [f32; 2]) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size[0], size[1]), egui::Sense::hover());
    let mut window = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(rect)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    window.set_clip_rect(rect.intersect(ui.clip_rect()));
    app.show(&mut window);
    ui.painter().rect_stroke(
        rect.expand(1.0),
        0.0,
        ui.visuals().widgets.noninteractive.bg_stroke,
        egui::StrokeKind::Outside,
    );
}
