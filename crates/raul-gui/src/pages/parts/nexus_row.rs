// SPDX-License-Identifier: GPL-3.0-only
//! `NexusRow.vue`: the Nexus Mods account as one tall row. Without a key it says what a key does, links to where to
//! get one and holds the field; with a key it says who it is, shows the plan as a tag, says in one line what that
//! means and has a menu to check, replace or remove the key. The key is typed into a masked field and never drawn
//! back: nothing of a stored key is read into the window.
//!
//! The row takes plain [`NexusView`] data and answers with [`Act`]s; the page owns the key's state
//! (`raul_ui_model::pages::nexus::State`) and runs the jobs. The key saves as it is typed, as in the demo: once it has
//! been left alone for a moment and is long enough to be a key (half a key is no key). Enter saves at once. The app
//! keeps what the demo lacks: Save beside the field, for a key shorter than that, and a note when the machine has no
//! keyring.

use crate::ui::avatar::Avatar;
use crate::ui::button::{Button, Kind as ButtonKind};
use crate::ui::field::{Field, Type};
use crate::ui::grid::{RowParts, Track};
use crate::ui::link::Link;
use crate::ui::more::More;
use crate::ui::notice::{Kind as NoticeKind, Notice};
use crate::ui::row::Row;
use crate::ui::status::{Kind as StatusKind, Status};
use crate::ui::tag::Tag;
use crate::ui::types::{IconName, MenuItem, Tone};
use eframe::egui;
use raul_ui_model::pages::nexus::{self, KeyStatus, Op, Source};
use raul_ui_model::pages::settings::Fetch;

crate::texts!(TEXTS {
    NAME = "Nexus Mods";
    CHECKING_KEY = "Checking your key…";
    CHECKING = "Checking…";
    GET_KEY = "Get your key";
    KEY_HELP = "A Premium account downloads every mod by itself; without one you open each page.";
    FIELD = "Paste your Nexus key";
    SAVE = "Save";
    SAVE_FILE = "Save in a file";
    CANCEL = "Cancel";
    ACCOUNT = "Nexus account";
    PREMIUM = "Premium";
    FREE = "Free";
    NOT_CHECKED = "Not checked";
    KEY_SAVED = "Key saved";
    WHAT_PREMIUM = "Every Nexus mod downloads by itself";
    WHAT_FREE = "Free account: you open each mod page, the file is picked up";
    WHAT_REFUSED = "Nexus refused this key";
    WHAT_OFFLINE = "No connection to Nexus. The key is kept";
    WHAT_UNKNOWN = "Not checked yet";
    MENU_TITLE = "More: check, replace or remove the key";
    CHECK_NOW = "Check now";
    REPLACE_KEY = "Replace key";
    REMOVE_KEY = "Remove key…";
    KEPT_IN = "Kept in";
    KEPT_KEYRING = "System keyring";
    KEPT_FILE = "A private file";
    KEPT_ENV = "NEXUS_API_KEY of this computer";
    NO_KEYRING = "No system keyring is available here, so Save keeps the key in a file in the settings folder that only you can read. You can also set the NEXUS_API_KEY environment variable before you start the Toolbox.";
    READING = "Reading the key status";
    UNREAD = "The key status could not be read";
    UNREAD_DETAIL = "Nothing changed. The line below says why.";
    NOT_CHANGED = "The key was not changed";
    NOT_CHANGED_DETAIL = "Nothing changed. The line below says why.";
    TRY_AGAIN = "Try again";
});

/// What the person did in the row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Act {
    /// Save the typed key (Enter or Save).
    Save,
    /// Show the field to replace the key (`true`), or bring the account back (`false`).
    Replace(bool),
    /// Ask Nexus about the key.
    Check,
    /// Remove the key: the page asks first.
    Remove,
    /// Open the page where a key is made.
    GetKey,
    /// Read the key status again.
    Retry,
}

/// The plan as a tag: its words, tone and icon.
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    /// Its words.
    pub label: String,
    /// Its tone.
    pub tone: Option<Tone>,
    /// Its icon.
    pub icon: Option<IconName>,
}

/// What stands beside the key field: the Save button, and Cancel while a key is replaced.
const BESIDE: f32 = 150.0;
const BESIDE_REPLACING: f32 = 230.0;
/// What the avatar and the words before the field of the key row ask for, at least.
const AVATAR_AND_WORDS: f32 = 240.0;
/// The least width of the key field.
const MIN_FIELD: f32 = 120.0;
/// How long the key is left alone before it saves by itself (the demo waits 800 ms).
const AUTO_SAVE_AFTER: std::time::Duration = std::time::Duration::from_millis(800);
/// The least length of a typed key that saves by itself: shorter is still being typed (the demo's 16).
const AUTO_SAVE_LEN: usize = 16;

/// Whether the typed key saves by itself now. `edited` is when the field last changed (kept in `ctx` between frames),
/// `len` the typed key's length, `busy` whether something runs on the key and `now` the time. Asks for a frame at
/// the moment the wait ends, so an idle window repaints only while a key waits to be saved.
fn auto_save(
    ctx: &egui::Context,
    id: egui::Id,
    changed: bool,
    len: usize,
    busy: bool,
    now: std::time::Instant,
) -> bool {
    if changed {
        ctx.data_mut(|d| d.insert_temp(id, now));
    }
    let Some(edited) = ctx.data(|d| d.get_temp::<std::time::Instant>(id)) else {
        return false;
    };
    if len < AUTO_SAVE_LEN {
        ctx.data_mut(|d| d.remove::<std::time::Instant>(id));
        return false;
    }
    let waited = now.saturating_duration_since(edited);
    if busy {
        return false;
    }
    if waited >= AUTO_SAVE_AFTER {
        ctx.data_mut(|d| d.remove::<std::time::Instant>(id));
        return true;
    }
    ctx.request_repaint_after(AUTO_SAVE_AFTER.saturating_sub(waited));
    false
}

/// A row of a key that is not there yet, or being replaced.
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyView {
    /// The field replaces a key: Cancel brings the account back.
    pub replacing: bool,
    /// Something runs: the field waits.
    pub busy: bool,
    /// A key is typed: Save can be pressed.
    pub typed: bool,
    /// The words of Save: it keeps the key in a file when the machine has no keyring.
    pub save: &'static str,
    /// The machine has no keyring.
    pub no_keyring: bool,
    /// Why the last change did not happen.
    pub failed: Option<String>,
}

/// A row of an account.
#[derive(Debug, Clone, PartialEq)]
pub struct AccountView {
    /// The account's name.
    pub name: String,
    /// The plan.
    pub plan: Plan,
    /// One line of what that means.
    pub line: String,
    /// A check runs.
    pub checking: bool,
    /// The items of the menu: check, replace and remove, and where the key is kept.
    pub items: Vec<MenuItem>,
}

/// What the row shows.
#[derive(Debug, Clone, PartialEq)]
pub enum NexusView {
    /// The status is read.
    Reading,
    /// It could not be read: why.
    Unread(String),
    /// The key is saved and checked.
    Saving,
    /// The field.
    Key(KeyView),
    /// The account.
    Account(AccountView),
}

/// The key of a menu item's act.
const CHECK: &str = "check";
/// The id of the item that replaces the key.
const REPLACE: &str = "replace";
/// The id of the item that removes the key.
const REMOVE: &str = "remove";

/// The plan tag of a key: what the last check found. A check Nexus refused, or one that could not reach it, counts as
/// not checked (the demo's warn tag).
pub fn plan_of(status: &KeyStatus, failed: bool) -> Plan {
    if failed || matches!(status.check.as_deref(), Some("refused" | "offline")) {
        return Plan {
            label: NOT_CHECKED.to_owned(),
            tone: Some(Tone::Warn),
            icon: None,
        };
    }
    match status.is_premium {
        Some(true) => Plan {
            label: PREMIUM.to_owned(),
            tone: Some(Tone::Ok),
            icon: Some(IconName::Star),
        },
        Some(false) => Plan {
            label: FREE.to_owned(),
            tone: Some(Tone::Info),
            icon: None,
        },
        None => Plan {
            label: KEY_SAVED.to_owned(),
            tone: None,
            icon: None,
        },
    }
}

/// The line under the account's name: what the plan means, or why the account is not known.
pub fn line_of(status: &KeyStatus, failed: Option<&str>) -> String {
    if let Some(why) = failed {
        return why.to_owned();
    }
    match (status.check.as_deref(), status.is_premium) {
        (Some("refused"), _) => WHAT_REFUSED,
        (Some("offline"), _) => WHAT_OFFLINE,
        (_, Some(true)) => WHAT_PREMIUM,
        (_, Some(false)) => WHAT_FREE,
        _ => WHAT_UNKNOWN,
    }
    .to_owned()
}

/// The menu of an account: check, replace and remove (the last two wait while the key comes from the environment,
/// which only its owner changes), and where the key is kept.
pub fn items_of(status: &KeyStatus, busy: bool) -> Vec<MenuItem> {
    let env = status.source == Some(Source::Env);
    let (kept, icon) = match status.source {
        Some(Source::Env) => (KEPT_ENV, IconName::Lock),
        Some(Source::File) => (KEPT_FILE, IconName::Key),
        _ => (KEPT_KEYRING, IconName::Key),
    };
    let mut check = MenuItem::item(CHECK_NOW);
    check.icon = Some(IconName::Refresh);
    check.dis = busy;
    check.id = Some(CHECK.to_owned());
    let mut replace = MenuItem::item(REPLACE_KEY);
    replace.icon = Some(IconName::Edit);
    replace.dis = env || busy;
    replace.id = Some(REPLACE.to_owned());
    let mut remove = MenuItem::item(REMOVE_KEY);
    remove.icon = Some(IconName::Trash);
    remove.danger = true;
    remove.dis = env || busy;
    remove.id = Some(REMOVE.to_owned());
    let mut place = MenuItem::item(KEPT_IN);
    place.icon = Some(icon);
    place.dis = true;
    place.note = Some(kept.to_owned());
    vec![check, replace, remove, MenuItem::sep(), place]
}

/// What the row shows for the key's state; `replacing` is whether the field shows over a saved key.
pub fn view_of(state: &nexus::State, replacing: bool) -> NexusView {
    let status = match &state.status {
        Fetch::Idle | Fetch::Loading => return NexusView::Reading,
        Fetch::Failed(why) => return NexusView::Unread(why.clone()),
        Fetch::Ready(status) => status,
    };
    let busy = state.busy();
    if state.op == Op::Saving {
        return NexusView::Saving;
    }
    if !status.key_set() || replacing {
        return NexusView::Key(KeyView {
            replacing: replacing && status.key_set(),
            busy,
            typed: !state.draft.is_empty(),
            save: if status.saves_to_file() {
                SAVE_FILE
            } else {
                SAVE
            },
            no_keyring: !status.keyring_available && status.source != Some(Source::Env),
            failed: state.failed.clone(),
        });
    }
    let failed = state.failed.as_deref();
    NexusView::Account(AccountView {
        name: status
            .user_name
            .clone()
            .unwrap_or_else(|| ACCOUNT.to_owned()),
        plan: plan_of(status, failed.is_some()),
        line: line_of(status, failed),
        checking: state.op == Op::Checking,
        items: items_of(status, busy),
    })
}

/// The grid of the key's row: the avatar, the words, the field.
fn key_parts() -> RowParts {
    RowParts {
        lead: Some(Track::Px(40.0)),
        acts: Some(Track::MaxContent),
        ..RowParts::default()
    }
}

/// The grid of an account's row: the avatar, the name, the plan, the menu.
fn account_parts() -> RowParts {
    RowParts {
        lead: Some(Track::Px(40.0)),
        tags: Some(Track::MaxContent),
        menu: true,
        ..RowParts::default()
    }
}

/// Draws the row. `draft` is the key being typed: the field edits it in place, so it lives in the page's state, not
/// in the view. Answers what the person did.
pub fn show(ui: &mut egui::Ui, view: &NexusView, draft: &mut String) -> Vec<Act> {
    let mut acts = Vec::new();
    match view {
        NexusView::Reading => {
            Notice::new(NoticeKind::Acc, READING).spin(true).show(ui);
        }
        NexusView::Unread(why) => {
            let mut retry = false;
            Notice::new(NoticeKind::Err, UNREAD)
                .details(format!("{UNREAD_DETAIL}\n{why}"))
                .action(|ui| {
                    retry = Button::new()
                        .kind(ButtonKind::Ghost)
                        .sm(true)
                        .label(TRY_AGAIN)
                        .show(ui)
                        .clicked();
                })
                .show(ui);
            if retry {
                acts.push(Act::Retry);
            }
        }
        NexusView::Saving => {
            Row::new()
                .parts(key_parts())
                .tall(true)
                .name(NAME)
                .sub(CHECKING_KEY)
                .lead_slot(|ui| {
                    Avatar::new().icon(IconName::Key).show(ui);
                })
                .acts_slot(|ui| {
                    Status::new().kind(StatusKind::Run).label(CHECKING).show(ui);
                })
                .last(true)
                .show(ui);
        }
        NexusView::Key(key) => key_row(ui, key, draft, &mut acts),
        NexusView::Account(account) => account_row(ui, account, &mut acts),
    }
    acts
}

/// The row of a key to paste.
fn key_row(ui: &mut egui::Ui, key: &KeyView, draft: &mut String, acts: &mut Vec<Act>) {
    // The room of the whole row: the slot of the field is as wide as its content, so it cannot say how much is left.
    let row_width = ui.available_width();
    let mut get = false;
    let mut cancel = false;
    let mut save = false;
    let mut enter = false;
    let mut auto = false;
    Row::new()
        .parts(key_parts())
        .tall(true)
        .name(NAME)
        .lead_slot(|ui| {
            Avatar::new().icon(IconName::Key).show(ui);
        })
        .sub_slot(|ui| {
            ui.label(KEY_HELP);
            get |= Link::new(GET_KEY).show(ui).clicked();
        })
        .acts_slot(|ui| {
            let id = egui::Id::NULL.with("nexus-key-field");
            // The demo's column is as wide as its field is; a field in a row takes the room it is given.
            let out = ui
                .scope(|ui| {
                    // In a narrow window the field gives way to the button (and Cancel) beside it.
                    let beside = if key.replacing {
                        BESIDE_REPLACING
                    } else {
                        BESIDE
                    };
                    let room = (row_width - AVATAR_AND_WORDS - beside)
                        .clamp(MIN_FIELD, crate::ui::field::WIDTH_COMPACT);
                    ui.set_max_width(room);
                    Field::new(id, draft, FIELD)
                        .kind(Type::Password)
                        .compact(true)
                        .icon(IconName::Key)
                        .dis(key.busy)
                        .show(ui)
                })
                .inner;
            enter |= out.enter;
            let typed = draft.trim().chars().count();
            auto |= auto_save(
                ui.ctx(),
                id.with("auto-save"),
                out.response.changed(),
                typed,
                key.busy,
                std::time::Instant::now(),
            );
            save |= Button::new()
                .kind(ButtonKind::Primary)
                .sm(true)
                .label(key.save)
                .dis(!key.typed || key.busy)
                .show(ui)
                .clicked();
            if key.replacing {
                cancel |= Button::new()
                    .kind(ButtonKind::Ghost)
                    .sm(true)
                    .label(CANCEL)
                    .show(ui)
                    .clicked();
            }
        })
        .last(true)
        .show(ui);
    if get {
        acts.push(Act::GetKey);
    }
    if cancel {
        acts.push(Act::Replace(false));
    }
    if (save || enter || auto) && key.typed && !key.busy {
        acts.push(Act::Save);
    }
    if key.no_keyring {
        Notice::new(NoticeKind::Info, NO_KEYRING).show(ui);
    }
    if let Some(why) = &key.failed {
        Notice::new(NoticeKind::Err, NOT_CHANGED)
            .details(format!("{NOT_CHANGED_DETAIL}\n{why}"))
            .show(ui);
    }
}

/// The row of an account.
fn account_row(ui: &mut egui::Ui, account: &AccountView, acts: &mut Vec<Act>) {
    let mut pick = None;
    Row::new()
        .parts(account_parts())
        .tall(true)
        .name(account.name.clone())
        .sub(account.line.clone())
        .lead_slot(|ui| {
            Avatar::new().name(account.name.clone()).show(ui);
        })
        .tags_slot(|ui| {
            if account.checking {
                Status::new().kind(StatusKind::Run).label(CHECKING).show(ui);
            } else {
                let mut tag = Tag::new(account.plan.label.clone()).tone(account.plan.tone);
                if let Some(icon) = account.plan.icon {
                    tag = tag.icon(icon);
                }
                tag.show(ui);
            }
        })
        .menu_slot(|ui| {
            pick = pick.or(More::new(&account.items, MENU_TITLE).show(ui).pick);
        })
        .last(true)
        .show(ui);
    let item = pick
        .and_then(|at| account.items.get(at))
        .and_then(|item| item.id.as_deref());
    match item {
        Some(CHECK) => acts.push(Act::Check),
        Some(REPLACE) => acts.push(Act::Replace(true)),
        Some(REMOVE) => acts.push(Act::Remove),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing;
    use egui_kittest::kittest::Queryable;

    fn status(source: Option<Source>, user: Option<&str>, premium: Option<bool>) -> KeyStatus {
        KeyStatus {
            source,
            keyring_available: true,
            env_set: false,
            problem: None,
            user_name: user.map(str::to_owned),
            is_premium: premium,
            checked_at: None,
            check: None,
        }
    }

    #[test]
    fn the_plan_is_what_the_check_found_and_a_refused_check_is_not_checked() {
        let premium = plan_of(&status(Some(Source::Keyring), None, Some(true)), false);
        assert_eq!(premium.label, PREMIUM);
        assert_eq!(premium.tone, Some(Tone::Ok));
        assert_eq!(premium.icon, Some(IconName::Star));
        let free = plan_of(&status(Some(Source::Keyring), None, Some(false)), false);
        assert_eq!((free.label.as_str(), free.tone), (FREE, Some(Tone::Info)));
        let unknown = plan_of(&status(Some(Source::Keyring), None, None), false);
        assert_eq!((unknown.label.as_str(), unknown.tone), (KEY_SAVED, None));
        let mut refused = status(Some(Source::Keyring), None, Some(true));
        refused.check = Some("refused".to_owned());
        assert_eq!(plan_of(&refused, false).label, NOT_CHECKED);
        assert_eq!(plan_of(&refused, false).tone, Some(Tone::Warn));
        assert_eq!(
            plan_of(&status(Some(Source::Keyring), None, Some(true)), true).label,
            NOT_CHECKED
        );
    }

    #[test]
    fn the_line_says_what_the_plan_means_or_why_it_is_not_known() {
        let line = |premium, check: Option<&str>, failed| {
            let mut s = status(Some(Source::Keyring), None, premium);
            s.check = check.map(str::to_owned);
            line_of(&s, failed)
        };
        assert_eq!(line(Some(true), None, None), WHAT_PREMIUM);
        assert_eq!(line(Some(false), None, None), WHAT_FREE);
        assert_eq!(line(None, None, None), WHAT_UNKNOWN);
        assert_eq!(line(Some(true), Some("refused"), None), WHAT_REFUSED);
        assert_eq!(line(None, Some("offline"), None), WHAT_OFFLINE);
        assert_eq!(line(Some(true), None, Some("It broke")), "It broke");
    }

    #[test]
    fn the_menu_waits_while_busy_and_when_the_key_comes_from_the_environment() {
        let own = items_of(&status(Some(Source::Keyring), None, None), false);
        assert_eq!(own.len(), 5);
        assert!(own.iter().take(3).all(|i| !i.dis));
        assert!(own[2].danger);
        assert_eq!(own[4].note.as_deref(), Some(KEPT_KEYRING));
        let busy = items_of(&status(Some(Source::Keyring), None, None), true);
        assert!(busy.iter().take(3).all(|i| i.dis));
        let env = items_of(&status(Some(Source::Env), None, None), false);
        assert!(!env[0].dis && env[1].dis && env[2].dis);
        assert_eq!(env[4].note.as_deref(), Some(KEPT_ENV));
        let file = items_of(&status(Some(Source::File), None, None), false);
        assert_eq!(file[4].note.as_deref(), Some(KEPT_FILE));
    }

    #[test]
    fn the_view_follows_the_state_of_the_key() {
        let mut state = nexus::State::default();
        assert_eq!(view_of(&state, false), NexusView::Reading);
        state.status = Fetch::Failed("no".to_owned());
        assert_eq!(view_of(&state, false), NexusView::Unread("no".to_owned()));
        // No key: the field, with Save in a file when there is no keyring.
        let mut bare = status(None, None, None);
        bare.keyring_available = false;
        state.status = Fetch::Ready(bare);
        let NexusView::Key(key) = view_of(&state, false) else {
            panic!("no key shows the field");
        };
        assert!(key.no_keyring && !key.typed && !key.replacing);
        assert_eq!(key.save, SAVE_FILE);
        state.draft.0 = "typed".to_owned();
        let NexusView::Key(key) = view_of(&state, false) else {
            panic!("no key shows the field");
        };
        assert!(key.typed);
        // A saved key shows the account, or the field while it is replaced.
        state.status = Fetch::Ready(status(Some(Source::Keyring), Some("Courier6"), Some(true)));
        let NexusView::Account(account) = view_of(&state, false) else {
            panic!("a saved key shows the account");
        };
        assert_eq!(account.name, "Courier6");
        assert!(!account.checking);
        let NexusView::Key(key) = view_of(&state, true) else {
            panic!("replacing shows the field");
        };
        assert!(key.replacing && key.save == SAVE && !key.no_keyring);
        state.op = Op::Checking;
        let NexusView::Account(account) = view_of(&state, false) else {
            panic!("checking shows the account");
        };
        assert!(account.checking && account.items[0].dis);
        state.op = Op::Saving;
        assert_eq!(view_of(&state, false), NexusView::Saving);
        // An account without a name is called by what it is.
        state.op = Op::Idle;
        state.status = Fetch::Ready(status(Some(Source::Keyring), None, None));
        let NexusView::Account(account) = view_of(&state, false) else {
            panic!("a saved key shows the account");
        };
        assert_eq!(account.name, ACCOUNT);
    }

    #[test]
    fn a_long_enough_key_saves_by_itself_once_it_is_left_alone() {
        let ctx = egui::Context::default();
        let id = egui::Id::NULL.with("auto");
        let t0 = std::time::Instant::now();
        let after = |ms| t0 + std::time::Duration::from_millis(ms);
        // Typing: nothing saves while the key is short, or while it still changes.
        assert!(!auto_save(&ctx, id, true, 5, false, t0));
        assert!(!auto_save(&ctx, id, true, AUTO_SAVE_LEN, false, t0));
        assert!(!auto_save(
            &ctx,
            id,
            false,
            AUTO_SAVE_LEN,
            false,
            after(799)
        ));
        // A new letter starts the wait again.
        assert!(!auto_save(
            &ctx,
            id,
            true,
            AUTO_SAVE_LEN + 1,
            false,
            after(700)
        ));
        assert!(!auto_save(
            &ctx,
            id,
            false,
            AUTO_SAVE_LEN + 1,
            false,
            after(1_499)
        ));
        // Left alone long enough: it saves, once.
        assert!(auto_save(
            &ctx,
            id,
            false,
            AUTO_SAVE_LEN + 1,
            false,
            after(1_500)
        ));
        assert!(!auto_save(
            &ctx,
            id,
            false,
            AUTO_SAVE_LEN + 1,
            false,
            after(3_000)
        ));
    }

    #[test]
    fn a_short_key_a_busy_row_and_an_emptied_field_do_not_save_by_themselves() {
        let ctx = egui::Context::default();
        let id = egui::Id::NULL.with("auto");
        let t0 = std::time::Instant::now();
        let later = t0 + std::time::Duration::from_secs(5);
        assert!(!auto_save(&ctx, id, true, 15, false, t0));
        assert!(!auto_save(&ctx, id, false, 15, false, later), "too short");
        // Busy: it waits, and saves when the row is free (the key is still typed).
        assert!(!auto_save(&ctx, id, true, 20, true, t0));
        assert!(!auto_save(&ctx, id, false, 20, true, later), "busy");
        assert!(auto_save(&ctx, id, false, 20, false, later));
        // Emptied before the wait ended: the wait is forgotten.
        assert!(!auto_save(&ctx, id, true, 20, false, t0));
        assert!(!auto_save(&ctx, id, true, 0, false, t0));
        assert!(!auto_save(&ctx, id, false, 20, false, later), "forgotten");
    }

    #[test]
    fn the_key_field_takes_the_room_of_the_row_and_the_buttons_sit_at_its_end() {
        let view = NexusView::Key(KeyView {
            replacing: false,
            busy: false,
            typed: true,
            save: "Save",
            no_keyring: false,
            failed: None,
        });
        let mut draft = String::new();
        let h = testing::harness(move |ui| {
            ui.set_max_width(720.0);
            show(ui, &view, &mut draft);
        });
        let field = h.get_by_role(egui::accesskit::Role::PasswordInput).rect();
        let save = h.get_by_label("Save").rect();
        let get = h.get_by_label(GET_KEY).rect();
        // The accessible rect is the text area inside the field's padding.
        // The accessible rect is the text area; the field's box is the smallest painted rectangle round it.
        let boxed = testing::rects(&h)
            .iter()
            .filter(|r| r.rect.contains_rect(field) && r.rect.width() > field.width() + 1.0)
            .map(|r| r.rect.width())
            .fold(f32::MAX, f32::min);
        assert!(
            boxed >= 250.0,
            "the field is {boxed} points wide, not a narrow fixed width"
        );
        assert!(
            get.right() <= field.left(),
            "the words and the link are before the field"
        );
        assert!(save.left() >= field.right(), "Save is the last in the row");
    }
}
