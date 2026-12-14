// SPDX-License-Identifier: GPL-3.0-only
//! What the Side by side page shows, as plain data: built from the page's state once a frame, drawn by `ui.rs`, which
//! answers with [`Act`]s. Nothing here draws, so which pictures a pane shows, which words stand where a picture is
//! missing and which actions the bar offers are tested without a window (`PicsPage.vue`).

use super::loader::Slot;
use super::{
    COULD_NOT_PICS, NO_DATA_FOLDER, NO_PICTURES, PIC_BROKEN, PIC_CAPTION, PIC_FAILED, PIC_MISSING,
    PIC_NOT_TAKEN, PIC_SINGLE_NAME, PIC_VERSION_CURRENT, PIC_VERSION_NOW, PICS_BUSY_TOAST,
    PICS_RUNNING, PICS_RUNNING_NOTE, PICS_STEP, PROFILE_OF_A, PROFILE_OF_B, SHOW_BOTH, SHOW_ONE,
    TAKE_PICTURES_HOVER, TAKE_PICTURES_NO_INSTANCE,
};
use crate::ui::picture::{View as Zoom, Wheel};
use crate::ui::time_bar::eta_text;
use crate::ui::types::{IconName, MenuItem, TimeBar};
use eframe::egui;
use raul_ui_model::pages::mods_test::short_date;
use raul_ui_model::pages::side_by_side::Compare;
use raul_ui_model::progress::clock;
use raul_ui_service::pictures::PictureSet;
use std::fmt::Write as _;
use std::path::Path;

/// The place the card shows before any picture is taken: the first the engine visits.
pub const EMPTY_PLACE: &str = "goodsprings";

/// The most lines of the log the card shows: the end of it, where the failure is.
pub const LOG_LINES: usize = 600;

/// Which of the two pictures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    /// The one on the left, the older.
    A,
    /// The one on the right, the newer; the only one when one picture is shown.
    B,
}

impl Which {
    /// The letter on the picture's tag.
    pub fn letter(self) -> char {
        match self {
            Which::A => 'A',
            Which::B => 'B',
        }
    }

    /// What the menu that chooses the version of this picture is called.
    pub fn menu_name(self) -> &'static str {
        match self {
            Which::A => super::PIC_PICK_A,
            Which::B => super::PIC_PICK_B,
        }
    }

    /// What the menu that chooses the profile of this picture is called.
    pub fn profile_name(self) -> &'static str {
        match self {
            Which::A => PROFILE_OF_A,
            Which::B => PROFILE_OF_B,
        }
    }
}

/// "goodsprings" as "Goodsprings", "strip-skyline-from-south" as "Strip skyline from south".
pub fn place_name(id: &str) -> String {
    let spaced = id.replace(['-', '_'], " ");
    let mut chars = spaced.chars();
    chars.next().map_or_else(String::new, |c| {
        c.to_uppercase().chain(chars).collect::<String>()
    })
}

/// One set of pictures as the card lists it: its key among all profiles, the profile it was taken for, and the set.
#[derive(Debug, Clone)]
pub struct Listed {
    /// Names the set among all profiles: `<profile>/<set id>`.
    pub key: String,
    /// The profile the engine took it for.
    pub profile: String,
    /// The set as the engine stored it.
    pub set: PictureSet,
}

/// The place names of every set, sorted.
pub fn places_of(listed: &[Listed]) -> Vec<String> {
    let mut all: Vec<String> = listed
        .iter()
        .flat_map(|l| {
            l.set
                .places
                .iter()
                .cloned()
                .chain(l.set.failed.iter().map(|(place, _)| place.clone()))
        })
        .collect();
    all.sort();
    all.dedup();
    all
}

/// "28 Nov · profile": how a set is named in the menus.
pub fn set_name(set: &PictureSet) -> String {
    format!("{} \u{b7} {}", short_date(set.taken_at), set.variant)
}

/// Whether `entry` is the set of its Profile the engine would take again: the newest of that Profile, since a run writes
/// the Profile as it is now.
pub fn is_newest(entry: &Listed, listed: &[Listed]) -> bool {
    listed
        .iter()
        .filter(|l| l.profile == entry.profile)
        .max_by(|a, b| {
            a.set
                .taken_at
                .cmp(&b.set.taken_at)
                .then_with(|| a.set.id.cmp(&b.set.id))
        })
        .is_some_and(|newest| newest.key == entry.key)
}

/// What a press in a frame asks a run for: the frame's own Profile, which the menus above it may have set to a set of a
/// Profile other than the active one, and only while the frame shows the set the Profile is on now, because the engine
/// takes the pictures of the Profile as it is, not of a version it was.
pub fn asked(entry: &Listed, newest: bool, clicked: bool) -> Option<String> {
    (clicked && newest).then(|| entry.profile.clone())
}

/// The first line of a reason, short enough for the place of a picture.
pub fn short_why(why: &str) -> String {
    let line = why.lines().next().unwrap_or(why);
    let name = line.rsplit('/').next().unwrap_or(line);
    name.chars().take(90).collect()
}

/// The last `n` lines of `text`.
pub fn tail_lines(text: &str, n: usize) -> &str {
    let mut at = text.len();
    for _ in 0..n {
        match text[..at].rfind('\n') {
            Some(i) if i > 0 => at = i,
            _ => return text,
        }
    }
    &text[at + 1..]
}

/// How far a run of pictures has got, once it has taken a picture: the share of the places that have one, and the step
/// line naming the place being taken (the first one without a picture) and its number. `None` while no picture is there.
pub fn run_progress(places: &[String], taken: &[String]) -> Option<(f32, String)> {
    let done = places.iter().filter(|p| taken.contains(p)).count();
    if done == 0 || places.is_empty() {
        return None;
    }
    let next = places
        .iter()
        .find(|p| !taken.contains(p))
        .unwrap_or(&places[places.len() - 1]);
    #[allow(clippy::cast_precision_loss)]
    let fraction = done as f32 / places.len() as f32;
    let step = PICS_STEP
        .replace("{place}", &place_name(next))
        .replace("{n}", &(done + 1).min(places.len()).to_string())
        .replace("{total}", &places.len().to_string());
    Some((fraction, step))
}

/// Why Take pictures cannot start now; `None` when it can.
pub fn take_refusal(
    has_data: bool,
    has_instance: bool,
    busy: Option<&'static str>,
) -> Option<&'static str> {
    if !has_data {
        Some(NO_DATA_FOLDER)
    } else if !has_instance {
        Some(TAKE_PICTURES_NO_INSTANCE)
    } else {
        busy
    }
}

// ---------------------------------------------------------------------------------------------------------------
// What the person can do

/// What the person did in the page this frame.
#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    /// Take pictures: of the profile that is active now (`None`), or of the profile a picture shows.
    Take(Option<String>),
    /// Cancel the run.
    Cancel,
    /// Another location on the strip.
    Place(String),
    /// Show both pictures, or the one.
    Compare(Compare),
    /// Open the menu that chooses the profile of a picture.
    OpenProfiles(Which),
    /// Close that menu.
    CloseProfiles,
    /// Show the newest set of another profile in a picture (`key` of the set).
    Pick(Which, String),
    /// The wheel turned over a picture.
    Zoom(Wheel),
    /// A zoomed picture was dragged, by these fractions of the frame.
    Pan(egui::Vec2),
    /// A zoomed picture was double-clicked: show the pictures whole again.
    ResetZoom,
    /// Copy the words of the failure.
    Copy,
    /// Show or hide the log of the failed round.
    ToggleLog,
    /// Export the log of the failed round.
    ExportLog,
}

/// What an item of the ⋮ menu does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAct {
    /// Choose the profile of a picture.
    Profile(Which),
    /// Show the pictures this way.
    Compare(Compare),
}

// ---------------------------------------------------------------------------------------------------------------
// The bar

/// The profile menu that opens from the ⋮ menu.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileMenu {
    /// The picture it chooses the profile of.
    pub which: Which,
    /// The profiles that have pictures; the one the picture shows is ticked.
    pub items: Vec<MenuItem>,
    /// For each item, the key of the newest set of that profile.
    pub keys: Vec<String>,
}

/// The page bar.
#[derive(Debug, Clone, PartialEq)]
pub struct BarView {
    /// A run goes on: Cancel stands where Take pictures is.
    pub running: bool,
    /// Take pictures cannot be pressed now, and why.
    pub refusal: Option<&'static str>,
    /// What Take pictures says on hover when it can be pressed.
    pub hover: &'static str,
    /// The items of the ⋮ menu.
    pub items: Vec<MenuItem>,
    /// What each item does; `None` for a separator.
    pub acts: Vec<Option<MenuAct>>,
    /// The profile menu, while it is open.
    pub profiles: Option<ProfileMenu>,
}

// ---------------------------------------------------------------------------------------------------------------
// The body

/// The card of a round that did not end well.
#[derive(Debug, Clone, PartialEq)]
pub struct ErrorView {
    /// The line in bold.
    pub headline: String,
    /// What the engine said, behind Details; `None` when the headline says it all.
    pub details: Option<String>,
    /// The place the round failed at and what the engine said there.
    pub note: Option<String>,
    /// The words Copy puts on the clipboard.
    pub copy: String,
    /// The round left a log to view and export.
    pub has_log: bool,
    /// The log is shown.
    pub log_open: bool,
    /// The end of the log, while it is shown.
    pub log: Option<String>,
    /// The round failed and left no log.
    pub no_log: bool,
}

/// The run going on, on the job card.
#[derive(Debug, Clone, PartialEq)]
pub struct JobView {
    /// The step: which place is being taken.
    pub title: String,
    /// The bar under the title.
    pub bar: TimeBar,
    /// The line under the bar.
    pub note: String,
}

/// One version a picture can show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    /// Names the set among all profiles.
    pub key: String,
    /// How the menu calls it.
    pub label: String,
    /// It is the one the picture shows.
    pub cur: bool,
}

/// What stands in the place of a picture that is not there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blank {
    /// The line in bold above the words, before the first picture is taken.
    pub heading: Option<String>,
    /// The words: that the picture was not taken, or why it failed.
    pub text: String,
    /// The words are a failure.
    pub failed: bool,
}

/// What a pane draws in its frame.
#[derive(Clone)]
pub enum Art {
    /// A decoder is on the picture.
    Loading,
    /// The picture, as a texture.
    Ready(egui::TextureHandle),
    /// The file cannot be shown, and why.
    Broken(String),
    /// There is no picture of this place in this set.
    Blank(Blank),
}

impl std::fmt::Debug for Art {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Art::Loading => f.write_str("Loading"),
            Art::Ready(texture) => write!(f, "Ready({:?})", texture.id()),
            Art::Broken(why) => f.debug_tuple("Broken").field(why).finish(),
            Art::Blank(blank) => f.debug_tuple("Blank").field(blank).finish(),
        }
    }
}

/// Whether the pane offers to take the picture it lacks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Take {
    /// Not offered.
    No,
    /// The set is the one the profile is on: take pictures of this profile.
    Go(String),
    /// An older set: dimmed, with the reason.
    Later,
}

/// One picture with its head and caption.
#[derive(Debug, Clone)]
pub struct Pane {
    /// Which of the two it is.
    pub which: Which,
    /// With one tile the letter would be a stray mark: it names a picture only where two are shown.
    pub lone: bool,
    /// The set it shows, as the button of the version menu says it.
    pub version: String,
    /// The versions of its profile, newest first.
    pub versions: Vec<Version>,
    /// The profile, the version and the date, under the picture.
    pub caption: String,
    /// What the picture is, for assistive technology.
    pub label: String,
    /// What the frame draws.
    pub art: Art,
    /// The button that takes the picture the frame lacks.
    pub take: Take,
}

/// The body of the page.
#[derive(Debug, Clone)]
pub struct Body {
    /// The locations on the strip: `(id, label)`.
    pub places: Vec<(String, String)>,
    /// The location shown.
    pub place: String,
    /// Why the last round failed.
    pub error: Option<ErrorView>,
    /// The run going on.
    pub job: Option<JobView>,
    /// The pictures, none while a run goes on.
    pub panes: Vec<Pane>,
    /// The zoom and the pan the pictures share.
    pub zoom: Zoom,
}

/// What the page shows.
#[derive(Debug, Clone)]
pub struct Snapshot {
    /// The page bar.
    pub bar: BarView,
    /// Under it.
    pub body: Body,
}

// ---------------------------------------------------------------------------------------------------------------
// Building it

/// What the snapshot is built from.
pub struct Inputs<'a> {
    /// Every set of the profiles, oldest first.
    pub listed: &'a [Listed],
    /// The names of the profiles.
    pub profiles: &'a [String],
    /// The profile that is active.
    pub active: &'a str,
    /// The place shown; `None` before the card has a list of places.
    pub place: Option<&'a str>,
    /// Both pictures, or the one.
    pub compare: Compare,
    /// The key of the set in A.
    pub a: Option<&'a str>,
    /// The key of the set in B.
    pub b: Option<&'a str>,
    /// The zoom and the pan.
    pub zoom: Zoom,
    /// Why Take pictures cannot start now.
    pub refusal: Option<&'static str>,
    /// A run goes on.
    pub running: bool,
    /// The profile menu that is open.
    pub profiles_open: Option<Which>,
    /// The card of the last failed round.
    pub error: Option<ErrorView>,
    /// The run going on.
    pub job: Option<JobView>,
}

impl Inputs<'_> {
    /// Both pictures are shown.
    fn both(&self) -> bool {
        self.compare == Compare::SideBySide && self.a.is_some()
    }
}

/// The locations on the strip.
fn strip(places: &[String]) -> Vec<(String, String)> {
    places.iter().map(|p| (p.clone(), place_name(p))).collect()
}

/// The ⋮ menu: the profile of each picture, and the way to show them.
fn menu(inp: &Inputs<'_>) -> (Vec<MenuItem>, Vec<Option<MenuAct>>) {
    let mut items = Vec::new();
    let mut acts = Vec::new();
    if inp.listed.is_empty() {
        return (items, acts);
    }
    let both = inp.both();
    let mut profile = |which: Which, items: &mut Vec<MenuItem>| {
        items.push(MenuItem::item(which.profile_name()).icon(IconName::User));
        acts.push(Some(MenuAct::Profile(which)));
    };
    if both {
        profile(Which::A, &mut items);
    }
    profile(Which::B, &mut items);
    items.push(MenuItem::sep());
    acts.push(None);
    let (label, to) = if inp.compare == Compare::Single {
        (SHOW_BOTH, Compare::SideBySide)
    } else {
        (SHOW_ONE, Compare::Single)
    };
    items.push(MenuItem::item(label).icon(IconName::Camera));
    acts.push(Some(MenuAct::Compare(to)));
    (items, acts)
}

/// The key a pane shows.
fn key_of<'a>(inp: &Inputs<'a>, which: Which) -> Option<&'a str> {
    match which {
        Which::A => inp.a,
        Which::B => inp.b,
    }
}

/// The profile menu of `which`: the profiles that have pictures, each with the key of its newest set.
fn profile_menu(inp: &Inputs<'_>, which: Which) -> Option<ProfileMenu> {
    let shown = inp
        .listed
        .iter()
        .find(|l| Some(l.key.as_str()) == key_of(inp, which))
        .map(|l| l.profile.as_str());
    let mut items = Vec::new();
    let mut keys = Vec::new();
    for name in inp.profiles {
        let Some(newest) = inp.listed.iter().rev().find(|l| &l.profile == name) else {
            continue;
        };
        items.push(MenuItem::item(name.clone()).cur(Some(name.as_str()) == shown));
        keys.push(newest.key.clone());
    }
    (!items.is_empty()).then_some(ProfileMenu { which, items, keys })
}

/// The bar of the page.
fn bar(inp: &Inputs<'_>) -> BarView {
    let (items, acts) = menu(inp);
    BarView {
        running: inp.running,
        refusal: inp.refusal,
        hover: TAKE_PICTURES_HOVER,
        items,
        acts,
        profiles: inp.profiles_open.and_then(|which| profile_menu(inp, which)),
    }
}

/// The words that say what a picture is, for assistive technology: where it is from, how it is zoomed, and what is wrong
/// with it.
fn image_label(
    name: &str,
    place: &str,
    set: &PictureSet,
    zoom: Zoom,
    state: Option<&Slot>,
) -> String {
    let mut label = format!("{name}, {}, {}", place_name(place), set_name(set));
    if zoom.zoom > 1.0 {
        let _ = write!(label, ", zoom {:.0}x", zoom.zoom);
    }
    if zoom.pan != egui::Vec2::ZERO {
        label.push_str(", moved");
    }
    match state {
        Some(Slot::Loading) => label.push_str(", loading"),
        Some(Slot::Broken(why)) => {
            let _ = write!(label, ", cannot be shown: {}", short_why(why));
        }
        Some(Slot::Ready(..)) => {}
        None => label.push_str(", no picture of this place in this set"),
    }
    label
}

/// The pane of the set `entry` for `place`; `slot_of` says what its file is.
fn pane(
    inp: &Inputs<'_>,
    which: Which,
    entry: &Listed,
    place: &str,
    slot_of: &mut dyn FnMut(&Path) -> Slot,
) -> Pane {
    let set = &entry.set;
    let single = inp.compare == Compare::Single;
    let has = set.places.iter().any(|p| p == place);
    let slot = has.then(|| slot_of(&set.file_of(place)));
    let name = if single {
        PIC_SINGLE_NAME.to_owned()
    } else {
        format!("Picture {}", which.letter())
    };
    let newest = is_newest(entry, inp.listed);
    let failed = set.failed.iter().find(|(p, _)| p == place);
    let art = match &slot {
        Some(Slot::Loading) => Art::Loading,
        Some(Slot::Ready(texture, _)) => Art::Ready(texture.clone()),
        Some(Slot::Broken(why)) => Art::Broken(PIC_BROKEN.replace("{why}", &short_why(why))),
        None => Art::Blank(match failed {
            Some((_, why)) => Blank {
                heading: None,
                text: PIC_FAILED
                    .replace("{place}", &place_name(place))
                    .replace("{why}", why),
                failed: true,
            },
            None => Blank {
                heading: None,
                text: PIC_MISSING.replace("{place}", &place_name(place)),
                failed: false,
            },
        }),
    };
    let take = if has || inp.refusal.is_some() || failed.is_some() {
        Take::No
    } else if let Some(profile) = asked(entry, newest, true) {
        Take::Go(profile)
    } else {
        Take::Later
    };
    let version = if newest {
        PIC_VERSION_CURRENT.replace("{version}", &set_name(set))
    } else {
        set_name(set)
    };
    let versions = inp
        .listed
        .iter()
        .rev()
        .filter(|l| l.profile == entry.profile)
        .map(|l| Version {
            key: l.key.clone(),
            label: if is_newest(l, inp.listed) {
                PIC_VERSION_CURRENT.replace("{version}", &set_name(&l.set))
            } else {
                set_name(&l.set)
            },
            cur: l.key == entry.key,
        })
        .collect();
    Pane {
        which,
        lone: single || inp.a.is_none(),
        version,
        versions,
        caption: PIC_CAPTION
            .replace("{profile}", &entry.profile)
            .replace("{version}", &set_name(set)),
        label: image_label(&name, place, set, inp.zoom, slot.as_ref()),
        art,
        take,
    }
}

/// The pane before any picture is taken: laid out as the pictures are, with the words that say which place and which
/// version it will show and that none has been taken.
fn placeholder(inp: &Inputs<'_>, place: &str) -> Pane {
    let said = PIC_NOT_TAKEN
        .replace("{place}", &place_name(place))
        .replace("{profile}", inp.active)
        .replace("{version}", PIC_VERSION_NOW);
    Pane {
        which: Which::B,
        lone: true,
        version: PIC_VERSION_NOW.to_owned(),
        versions: vec![Version {
            key: String::new(),
            label: PIC_VERSION_NOW.to_owned(),
            cur: true,
        }],
        caption: PIC_CAPTION
            .replace("{profile}", inp.active)
            .replace("{version}", PIC_VERSION_NOW),
        label: said.clone(),
        art: Art::Blank(Blank {
            heading: Some(NO_PICTURES.to_owned()),
            text: said,
            failed: false,
        }),
        take: Take::No,
    }
}

/// The pictures of the place: set A and set B (or B alone), or the placeholder before any is taken.
fn panes(inp: &Inputs<'_>, place: &str, slot_of: &mut dyn FnMut(&Path) -> Slot) -> Vec<Pane> {
    if inp.listed.is_empty() {
        return vec![placeholder(inp, place)];
    }
    let mut picks = Vec::new();
    if inp.both() {
        picks.push(Which::A);
    }
    picks.push(Which::B);
    picks
        .into_iter()
        .filter_map(|which| {
            let key = key_of(inp, which)?;
            let entry = inp.listed.iter().find(|l| l.key == key)?;
            Some(pane(inp, which, entry, place, slot_of))
        })
        .collect()
}

/// What the page shows now. `places` are the locations the sets have, `slot_of` what a picture's file is.
pub fn snapshot(
    inp: &Inputs<'_>,
    places: &[String],
    slot_of: &mut dyn FnMut(&Path) -> Slot,
) -> Snapshot {
    // Before the first run the card still has its whole layout, with a place to stand in for the ones to come.
    let stand_in = [EMPTY_PLACE.to_owned()];
    let strip_of = if inp.listed.is_empty() {
        &stand_in[..]
    } else {
        places
    };
    let place = inp
        .place
        .map(str::to_owned)
        .or_else(|| inp.listed.is_empty().then(|| EMPTY_PLACE.to_owned()));
    let panes = match (&place, inp.job.is_some()) {
        (Some(place), false) => panes(inp, place, slot_of),
        _ => Vec::new(),
    };
    Snapshot {
        bar: bar(inp),
        body: Body {
            places: strip(strip_of),
            place: place.unwrap_or_default(),
            error: inp.error.clone(),
            job: inp.job.clone(),
            panes,
            zoom: inp.zoom,
        },
    }
}

/// The card of a failed round. `said` is the place the round failed at and what the engine said there, `log` the text of
/// the round's log when it left one, and `failed_round` that the round that failed made pictures to look at.
pub fn error_view(
    why: &str,
    said: Option<(&str, &str)>,
    log: Option<&str>,
    log_open: bool,
    failed_round: bool,
) -> ErrorView {
    if why == PICS_BUSY_TOAST {
        // A press refused because a run is already going says that, once.
        return ErrorView {
            headline: why.to_owned(),
            details: None,
            note: None,
            copy: why.to_owned(),
            has_log: false,
            log_open: false,
            log: None,
            no_log: false,
        };
    }
    let mut copy = format!("{COULD_NOT_PICS}\n{why}");
    let note = said.map(|(place, said)| format!("{}: {said}", place_name(place)));
    if let Some(note) = &note {
        let _ = write!(copy, "\n{note}");
    }
    ErrorView {
        headline: COULD_NOT_PICS.to_owned(),
        details: Some(why.to_owned()),
        note,
        copy,
        has_log: log.is_some(),
        log_open: log_open && log.is_some(),
        log: log
            .filter(|_| log_open)
            .map(|text| tail_lines(text, LOG_LINES).to_owned()),
        no_log: log.is_none() && failed_round,
    }
}

/// The job card of a run that has gone on `secs` seconds and has taken the pictures of the places in `taken`.
pub fn job_view(secs: u64, places: &[String], taken: &[String]) -> JobView {
    // Before the first picture the run is starting the game: the bar has no length yet. From the first one it counts the
    // pictures taken out of all of them, and the step says which place is next.
    let (title, fraction) = match run_progress(places, taken) {
        Some((fraction, step)) => (step, Some(fraction)),
        None => (PICS_RUNNING.to_owned(), None),
    };
    #[allow(clippy::cast_precision_loss)]
    let eta = fraction
        .filter(|f| *f > 0.0 && secs > 0)
        .map(|f| secs as f64 * f64::from(1.0 - f) / f64::from(f));
    JobView {
        title,
        bar: TimeBar {
            pct: Some(fraction.map_or(0.0, |f| (f * 100.0).clamp(0.0, 100.0))),
            total: Some(100.0),
            left: Some(clock(secs)),
            right: Some(eta_text(eta)),
            ind: fraction.is_none(),
            ..TimeBar::default()
        },
        note: PICS_RUNNING_NOTE.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn set(id: &str, at: u64, places: &[&str], failed: &[(&str, &str)]) -> PictureSet {
        PictureSet {
            id: id.into(),
            taken_at: at,
            variant: "profile".into(),
            folder: PathBuf::from("/data").join(id),
            places: places.iter().map(|p| (*p).to_owned()).collect(),
            failed: failed
                .iter()
                .map(|(p, w)| ((*p).to_owned(), (*w).to_owned()))
                .collect(),
            log: None,
        }
    }

    fn listed(profile: &str, id: &str, at: u64, places: &[&str]) -> Listed {
        Listed {
            key: format!("{profile}/{id}"),
            profile: profile.into(),
            set: set(id, at, places, &[]),
        }
    }

    fn names(n: &[&str]) -> Vec<String> {
        n.iter().map(|s| (*s).to_owned()).collect()
    }

    struct Fx {
        listed: Vec<Listed>,
        profiles: Vec<String>,
    }

    impl Fx {
        fn inputs(&self) -> Inputs<'_> {
            Inputs {
                listed: &self.listed,
                profiles: &self.profiles,
                active: "Default",
                place: Some("novac"),
                compare: Compare::SideBySide,
                a: Some("Default/old"),
                b: Some("Default/new"),
                zoom: Zoom::default(),
                refusal: None,
                running: false,
                profiles_open: None,
                error: None,
                job: None,
            }
        }
    }

    fn fx() -> Fx {
        Fx {
            listed: vec![
                listed("Default", "old", 1_732_752_000, &["novac"]),
                listed("Default", "new", 1_732_838_400, &["novac", "primm"]),
                listed("Other", "x", 1_732_924_800, &["novac"]),
            ],
            profiles: names(&["Default", "Other", "Empty"]),
        }
    }

    fn loading(_: &Path) -> Slot {
        Slot::Loading
    }

    #[test]
    fn the_bar_offers_the_profile_of_each_picture_and_the_way_to_show_them() {
        let f = fx();
        let snap = snapshot(&f.inputs(), &places_of(&f.listed), &mut loading);
        let labels: Vec<_> = snap
            .bar
            .items
            .iter()
            .map(|i| i.label.clone().unwrap_or_default())
            .collect();
        assert_eq!(
            labels,
            [PROFILE_OF_A, PROFILE_OF_B, "", SHOW_ONE],
            "the separator has no label"
        );
        assert_eq!(
            snap.bar.acts,
            [
                Some(MenuAct::Profile(Which::A)),
                Some(MenuAct::Profile(Which::B)),
                None,
                Some(MenuAct::Compare(Compare::Single)),
            ]
        );
        // One picture: A has nothing to choose, and the way back is offered.
        let mut one = f.inputs();
        one.compare = Compare::Single;
        let snap = snapshot(&one, &places_of(&f.listed), &mut loading);
        assert_eq!(
            snap.bar.acts,
            [
                Some(MenuAct::Profile(Which::B)),
                None,
                Some(MenuAct::Compare(Compare::SideBySide)),
            ]
        );
        assert_eq!(snap.body.panes.len(), 1);
        assert!(snap.body.panes[0].lone);
    }

    #[test]
    fn the_profile_menu_lists_the_profiles_that_have_pictures_and_ticks_the_one_shown() {
        let f = fx();
        let mut inp = f.inputs();
        inp.profiles_open = Some(Which::B);
        let snap = snapshot(&inp, &places_of(&f.listed), &mut loading);
        let menu = snap.bar.profiles.expect("the menu is open");
        assert_eq!(menu.which, Which::B);
        assert_eq!(menu.keys, ["Default/new", "Other/x"], "the newest of each");
        assert_eq!(
            menu.items.iter().map(|i| i.cur).collect::<Vec<_>>(),
            [Some(true), Some(false)],
            "Empty has no pictures and is not listed"
        );
    }

    #[test]
    fn a_pane_says_what_it_shows_and_what_is_wrong_with_it() {
        let f = fx();
        let mut inp = f.inputs();
        inp.zoom = Zoom {
            zoom: 2.0,
            pan: egui::vec2(-0.1, 0.0),
        };
        let snap = snapshot(&inp, &places_of(&f.listed), &mut loading);
        let [a, b] = &snap.body.panes[..] else {
            panic!("two panes");
        };
        assert_eq!((a.which, b.which), (Which::A, Which::B));
        assert!(!a.lone);
        assert_eq!(
            a.label,
            "Picture A, Novac, 28 Nov \u{b7} profile, zoom 2x, moved, loading"
        );
        assert_eq!(a.caption, "Default \u{b7} 28 Nov \u{b7} profile");
        assert_eq!(a.version, "28 Nov \u{b7} profile");
        assert_eq!(b.version, "29 Nov \u{b7} profile \u{b7} current");
        assert!(matches!(a.art, Art::Loading));
        // The versions of the picture's profile, newest first, the one shown ticked.
        assert_eq!(
            a.versions
                .iter()
                .map(|v| (v.key.as_str(), v.cur))
                .collect::<Vec<_>>(),
            [("Default/new", false), ("Default/old", true)]
        );
        // A file that cannot be shown says why, in the place and in words.
        let broken = snapshot(&f.inputs(), &places_of(&f.listed), &mut |_| {
            Slot::Broken("/a/b/novac.png: not a PNG\nmore".into())
        });
        let a = &broken.body.panes[0];
        assert!(a.label.ends_with(", cannot be shown: novac.png: not a PNG"));
        assert!(
            matches!(&a.art, Art::Broken(w) if w == "This picture cannot be shown: novac.png: not a PNG")
        );
    }

    #[test]
    fn a_set_without_the_place_offers_to_take_it_only_of_its_newest_version() {
        let f = fx();
        let mut inp = f.inputs();
        inp.place = Some("primm");
        let snap = snapshot(&inp, &places_of(&f.listed), &mut loading);
        let [a, b] = &snap.body.panes[..] else {
            panic!("two panes");
        };
        // A is an older version, B has the place.
        assert_eq!(a.take, Take::Later);
        assert_eq!(b.take, Take::No);
        assert!(a.label.ends_with(", no picture of this place in this set"));
        let Art::Blank(blank) = &a.art else {
            panic!("blank");
        };
        assert_eq!(blank.text, "This set has no picture of Primm.");
        assert!(!blank.failed);
        // The newest set of the profile can be asked for, and a refusal withdraws the offer.
        let mut newest = f.inputs();
        newest.place = Some("primm");
        newest.a = Some("Default/new");
        newest.b = Some("Other/x");
        let snap = snapshot(&newest, &places_of(&f.listed), &mut loading);
        assert_eq!(snap.body.panes[1].take, Take::Go("Other".into()));
        newest.refusal = Some(TAKE_PICTURES_NO_INSTANCE);
        let snap = snapshot(&newest, &places_of(&f.listed), &mut loading);
        assert_eq!(snap.body.panes[1].take, Take::No);
        assert_eq!(snap.bar.refusal, Some(TAKE_PICTURES_NO_INSTANCE));
    }

    #[test]
    fn a_place_that_failed_says_why_and_offers_no_retake() {
        let mut f = fx();
        f.listed[1].set.failed = vec![("bad".into(), "the game crashed".into())];
        let mut inp = f.inputs();
        inp.place = Some("bad");
        inp.compare = Compare::Single;
        let snap = snapshot(&inp, &places_of(&f.listed), &mut loading);
        let pane = &snap.body.panes[0];
        let Art::Blank(blank) = &pane.art else {
            panic!("blank");
        };
        assert_eq!(blank.text, "No picture of Bad: the game crashed");
        assert!(blank.failed);
        assert_eq!(pane.take, Take::No);
        assert_eq!(
            pane.label.matches("Picture,").count(),
            1,
            "one picture is just Picture"
        );
    }

    #[test]
    fn before_any_picture_the_card_has_its_layout_with_a_place_to_stand_in() {
        let f = Fx {
            listed: Vec::new(),
            profiles: names(&["Default"]),
        };
        let mut inp = f.inputs();
        inp.place = None;
        inp.a = None;
        inp.b = None;
        let snap = snapshot(&inp, &[], &mut loading);
        assert_eq!(
            snap.body.places,
            [("goodsprings".to_owned(), "Goodsprings".to_owned())]
        );
        assert_eq!(snap.body.place, "goodsprings");
        assert!(snap.bar.items.is_empty(), "nothing to compare yet");
        let [pane] = &snap.body.panes[..] else {
            panic!("one pane");
        };
        assert_eq!(pane.version, PIC_VERSION_NOW);
        let Art::Blank(blank) = &pane.art else {
            panic!("blank");
        };
        assert_eq!(blank.heading.as_deref(), Some(NO_PICTURES));
        assert_eq!(
            blank.text,
            "No picture of Goodsprings in Default, Current version, has been taken yet."
        );
    }

    #[test]
    fn a_run_that_goes_on_hides_the_pictures_and_shows_its_card() {
        let f = fx();
        let mut inp = f.inputs();
        inp.running = true;
        inp.job = Some(job_view(5, &names(&["a", "b"]), &[]));
        let snap = snapshot(&inp, &places_of(&f.listed), &mut loading);
        assert!(snap.bar.running);
        assert!(snap.body.panes.is_empty());
        assert!(snap.body.job.is_some());
    }

    #[test]
    fn the_card_counts_the_pictures_taken_out_of_all_of_them_from_the_first_one() {
        let places = names(&["goodsprings", "novac", "strip", "dam"]);
        let taken = |n: usize| places[..n].to_vec();
        assert_eq!(run_progress(&places, &taken(0)), None, "starting the game");
        assert_eq!(
            run_progress(&places, &taken(1)),
            Some((0.25, "Taking pictures: Novac (2 of 4)".to_owned()))
        );
        assert_eq!(
            run_progress(&places, &taken(3)),
            Some((0.75, "Taking pictures: Dam (4 of 4)".to_owned()))
        );
        let (fraction, step) = run_progress(&places, &taken(4)).unwrap();
        assert!((fraction - 1.0).abs() < f32::EPSILON);
        assert_eq!(step, "Taking pictures: Dam (4 of 4)");
        // A picture that is not of a place of the run does not count.
        assert_eq!(run_progress(&places, &["other".to_owned()]), None);
        // The job card: no length before the first picture, a share and a time left after it.
        let start = job_view(3, &places, &[]);
        assert_eq!(start.title, PICS_RUNNING);
        assert!(start.bar.ind);
        assert_eq!(start.bar.left.as_deref(), Some("0:03"));
        assert_eq!(start.bar.right.as_deref(), Some(eta_text(None).as_str()));
        let half = job_view(60, &places, &taken(2));
        assert_eq!(half.title, "Taking pictures: Strip (3 of 4)");
        assert!(!half.bar.ind);
        assert_eq!(half.bar.pct, Some(50.0));
        assert_eq!(
            half.bar.right.as_deref(),
            Some(eta_text(Some(60.0)).as_str())
        );
        assert_eq!(half.note, PICS_RUNNING_NOTE);
    }

    #[test]
    fn a_failure_is_one_card_with_its_words_its_place_and_its_log() {
        let v = error_view(
            "the game crashed",
            Some(("novac", "no frame")),
            Some("a\nb\nc"),
            true,
            true,
        );
        assert_eq!(v.headline, COULD_NOT_PICS);
        assert_eq!(v.details.as_deref(), Some("the game crashed"));
        assert_eq!(v.note.as_deref(), Some("Novac: no frame"));
        assert_eq!(
            v.copy,
            "The pictures could not be taken\nthe game crashed\nNovac: no frame"
        );
        assert!(v.has_log && v.log_open && !v.no_log);
        assert_eq!(v.log.as_deref(), Some("a\nb\nc"));
        // The log is kept shut until asked for.
        let shut = error_view("x", None, Some("a"), false, true);
        assert!(shut.has_log && !shut.log_open);
        assert_eq!(shut.log, None);
        // A failed round with no log says so; a refused press says only that.
        assert!(error_view("x", None, None, false, true).no_log);
        assert!(!error_view("x", None, None, false, false).no_log);
        let busy = error_view(PICS_BUSY_TOAST, None, None, false, false);
        assert_eq!(busy.headline, PICS_BUSY_TOAST);
        assert_eq!(busy.details, None);
    }

    #[test]
    fn take_pictures_names_what_is_missing_first() {
        assert_eq!(
            take_refusal(false, false, Some("busy")),
            Some(NO_DATA_FOLDER)
        );
        assert_eq!(
            take_refusal(true, false, Some("busy")),
            Some(TAKE_PICTURES_NO_INSTANCE)
        );
        assert_eq!(take_refusal(true, true, Some("busy")), Some("busy"));
        assert_eq!(take_refusal(true, true, None), None);
    }

    #[test]
    fn a_place_id_reads_as_words() {
        assert_eq!(place_name("goodsprings"), "Goodsprings");
        assert_eq!(
            place_name("strip-skyline-from-south"),
            "Strip skyline from south"
        );
        assert_eq!(place_name(""), "");
        assert_eq!(
            set_name(&set("x", 1_732_752_000, &[], &[])),
            "28 Nov \u{b7} profile"
        );
    }

    #[test]
    fn a_frame_takes_pictures_for_the_profile_it_shows_and_only_of_its_newest_set() {
        let older = listed("Other", "x", 1, &[]);
        let newest = listed("Other", "y", 2, &[]);
        let all = vec![older.clone(), newest.clone()];
        assert_eq!(asked(&newest, true, true), Some("Other".to_owned()));
        assert_eq!(asked(&newest, true, false), None);
        // An older version of the Profile: the engine photographs the Profile as it is now, so this asks for nothing.
        assert_eq!(asked(&older, false, true), None);
        assert!(is_newest(&newest, &all));
        assert!(!is_newest(&older, &all));
        // Each Profile has a newest of its own.
        let default = listed("Default", "z", 0, &[]);
        let both = vec![default.clone(), older, newest];
        assert!(is_newest(&default, &both), "Default's newest is its own");
    }

    #[test]
    fn a_reason_is_cut_to_the_file_name_and_a_line() {
        assert_eq!(
            short_why("/a/b/novac.png: not a PNG\nmore"),
            "novac.png: not a PNG"
        );
        assert_eq!(short_why(&"x".repeat(200)).len(), 90);
    }

    #[test]
    fn the_log_is_cut_to_its_last_lines() {
        let text = "one\ntwo\nthree\nfour";
        assert_eq!(tail_lines(text, 2), "three\nfour");
        assert_eq!(tail_lines(text, 9), text);
        assert_eq!(tail_lines("", 3), "");
    }

    #[test]
    fn the_places_of_all_sets_are_sorted_and_counted_once() {
        let mut l = fx().listed;
        l[2].set.failed = vec![("alpha".into(), "x".into())];
        assert_eq!(places_of(&l), ["alpha", "novac", "primm"]);
    }
}
