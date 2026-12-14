// SPDX-License-Identifier: GPL-3.0-only
//! The Side by side page of the Mods group (demo: "Side by side", US-TESTS-07 to 09): the location pictures the engine
//! took for every profile and each of its versions. A place is chosen by name, two pictures show it side by side (or one),
//! each with its profile and version chosen from a menu, and a zoom and a pan they share. Take pictures runs the engine
//! ([`raul_ui_service::pictures`]) for the active profile; the pictures are read from the data folder where it stored them.
//!
//! The page draws in the frame's slots: `view.rs` is the plain data and the pure functions that build it, `ui.rs` draws
//! it with the `ui` components and answers with [`view::Act`]s, `pictures.rs` takes in what happened, builds the snapshot
//! and applies the acts, and `loader.rs` lists the sets and decodes the pictures on threads.
//!
//! Where the app differs from the demo: the app has no World control (the pictures of the engine are of one world), a
//! picture shows the file the engine stored instead of a drawn scene, a version that is the newest of its profile says
//! so in its name, and Left and Right step through the locations while no field has the keys.
//!
//! The page follows its run whichever page is open ([`Page::background`]), so new pictures that come in elsewhere are
//! shown when the page is next drawn.

mod loader;
mod pictures;
mod ui;
pub mod view;

use super::mods_test::count;
use super::{Fixture, Page, PageCx};
use eframe::egui;
use raul_ui_model::pages::{PageId, View};

crate::texts!(TEXTS {
    PICS_JOB = "Taking pictures";
    LOCATIONS = "Locations";
    PROFILE_OF_A = "Profile of A\u{2026}";
    PROFILE_OF_B = "Profile of B\u{2026}";
    SHOW_BOTH = "Show both side by side";
    SHOW_ONE = "Show one picture";
    PIC_CAPTION = "{profile} \u{b7} {version}";
    PIC_VERSION_CURRENT = "{version} \u{b7} current";
    PIC_LOADING = "Loading the picture";
    PIC_MISSING = "This set has no picture of {place}.";
    PIC_BROKEN = "This picture cannot be shown: {why}";
    PIC_PICK_A = "Picture A";
    PIC_PICK_B = "Picture B";
    PIC_SINGLE_NAME = "Picture";
    PIC_NEW = "New pictures of {name}";
    COULD_NOT_PICS = "The pictures could not be taken";
    STOPPING_PICS = "Stopping the pictures";
    PICS_RUNNING = "The game is taking pictures";
    PICS_STEP = "Taking pictures: {place} ({n} of {total})";
    PICS_BUSY_TOAST = "Pictures are already being taken.";
    PICS_RUNNING_NOTE = "The game starts and takes pictures of each location";
    TAKE_PICTURES = "Take pictures";
    TAKE_PICTURES_HOVER = "The game starts and takes pictures of each location.";
    TAKE_PICTURES_NO_INSTANCE = "There is no Instance to take pictures of.";
    TAKE_PICTURES_OF_THIS = "Take pictures of this version";
    NO_DATA_FOLDER = "Raul has no data folder here, so it has nowhere to keep pictures.";
    TAKE_PICTURES_OLDER = "Pictures are taken of the version the Profile has now, not of an older one.";
    NO_PICTURES = "No pictures yet.";
    PIC_NOT_TAKEN = "No picture of {place} in {profile}, {version}, has been taken yet.";
    PIC_VERSION_NOW = "Current version";
    PIC_FAILED = "No picture of {place}: {why}";
    COPY_ERROR = "Copy";
    VIEW_LOG = "View log";
    HIDE_LOG = "Hide log";
    EXPORT_LOG = "Export log";
    EXPORT_LOG_TITLE = "Export the log of the pictures";
    EXPORT_FILE = "pictures-log.txt";
    EXPORT_DONE = "Log exported";
    EXPORT_FAILED = "The log could not be exported";
    LOG_NONE = "The run left no log.";
    LOG_SCROLL = "Log of the pictures";
    PICTURED = "{n} pictured";
});

/// The Side by side page: the pictures of the profiles and their versions, and the card that compares them.
#[derive(Debug, Default)]
pub struct SideBySidePage {
    /// The card: the place, the two pictures chosen, and the run that takes new ones.
    pub pictures: pictures::PicturesTab,
}

impl Page for SideBySidePage {
    fn view(&self) -> View {
        View::Page(PageId::SideBySide)
    }

    fn title(&self) -> &'static str {
        crate::catalogue::PAGE_SIDE_BY_SIDE
    }

    fn state_line(&self) -> String {
        PICTURED.replace("{n}", &count(self.pictures.count, "version"))
    }

    fn frame(
        &mut self,
        ui: &mut egui::Ui,
        shell: &crate::shell::frame::ShellView,
        cx: &mut PageCx<'_>,
    ) -> Option<crate::shell::frame::FrameEvents> {
        Some(self.pictures.draw(ui, shell, cx))
    }

    fn holds_profile(&self) -> bool {
        self.pictures.busy()
    }

    fn background(&mut self, cx: &mut PageCx<'_>) {
        self.pictures.follow(cx);
    }

    fn running_jobs(&self) -> Vec<super::RunningJob> {
        self.pictures
            .running()
            .map(|id| super::RunningJob {
                id,
                label: PICS_JOB,
            })
            .into_iter()
            .collect()
    }

    fn cancel_running(&mut self, id: raul_ui_model::job::JobId, cx: &mut PageCx<'_>) {
        self.pictures.cancel_running(id, cx);
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        TEXTS
    }
}

/// The Instance the fixtures test.
const FIXTURE_INSTANCE: &str = "/users/player/raul-storage/instance";

/// The states the page's tests run (UI-RULES S1): the card with no pictures yet. The pictures of a fixture are on disk,
/// so `examples/pictures.rs` makes the states that show them.
pub fn fixtures() -> Vec<Fixture> {
    let mut f = Fixture::new("empty", SideBySidePage::default());
    f.shell.instance = Some(FIXTURE_INSTANCE.to_owned());
    "Hardcore".clone_into(&mut f.shell.active_profile);
    vec![f]
}
