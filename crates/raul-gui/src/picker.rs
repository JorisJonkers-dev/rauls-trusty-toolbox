// SPDX-License-Identifier: GPL-3.0-only
//! The native folder and file dialogs (the Browse buttons).
//!
//! A dialog never runs on the UI thread: [`Picker::ask`] starts it on a thread of its own and the page takes the
//! answer with [`Picker::take`] on a later frame. What opens the dialog is a [`Backend`], so a test hands the page a
//! backend that answers at once and no test ever opens a window. The shell holds one [`Picker`] in
//! [`crate::pages::ShellState`]; Setup, Settings and the TTW page ask it, and the install of a Mod can next.
//!
//! On Linux the dialogs go through the XDG desktop portal (no GTK); when there is no session bus to ask it on, the
//! backend says so ([`Reply::Unavailable`]) and the page offers a field to type the path in. Cancelling answers
//! [`Reply::Cancelled`]: nothing changes.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};

/// What to ask the person for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Kind {
    /// A folder.
    Folder,
    /// A file; `extensions` (without the dot) narrow the list, empty shows every file.
    File {
        /// The extensions offered, such as `7z` and `zip`.
        extensions: Vec<String>,
    },
    /// A new file to save, named `file_name` by default; `extensions` narrow the list as for [`Kind::File`].
    Save {
        /// The name the dialog starts with.
        file_name: String,
        /// The extensions offered, such as `zip`.
        extensions: Vec<String>,
    },
}

/// One question for the person.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    /// The title of the dialog.
    pub title: String,
    /// A folder or a file.
    pub kind: Kind,
    /// Where the dialog opens, when the page knows a good place.
    pub start: Option<PathBuf>,
}

impl Ask {
    /// A folder.
    pub fn folder(title: impl Into<String>, start: Option<PathBuf>) -> Ask {
        Ask {
            title: title.into(),
            kind: Kind::Folder,
            start,
        }
    }

    /// A place to save a new file named `file_name`, with one of `extensions`.
    pub fn save(
        title: impl Into<String>,
        file_name: impl Into<String>,
        extensions: &[&str],
        start: Option<PathBuf>,
    ) -> Ask {
        Ask {
            title: title.into(),
            kind: Kind::Save {
                file_name: file_name.into(),
                extensions: extensions.iter().map(|e| (*e).to_owned()).collect(),
            },
            start,
        }
    }

    /// A file of one of `extensions`.
    pub fn file(title: impl Into<String>, extensions: &[&str], start: Option<PathBuf>) -> Ask {
        Ask {
            title: title.into(),
            kind: Kind::File {
                extensions: extensions.iter().map(|e| (*e).to_owned()).collect(),
            },
            start,
        }
    }
}

/// What the person did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply {
    /// They chose this path.
    Chosen(PathBuf),
    /// They closed the dialog: nothing changes.
    Cancelled,
    /// No dialog could open here; the page lets the person type the path.
    Unavailable,
}

/// Whatever opens the dialog. Called on a thread of its own; it may block until the person answers.
pub trait Backend: Send + Sync {
    /// Opens the dialog and waits for the answer.
    fn pick(&self, ask: &Ask) -> Reply;

    /// Whether a dialog can open at all, so a page can offer the typed path from the start.
    fn available(&self) -> bool {
        true
    }
}

/// The system dialogs.
#[derive(Debug, Default, Clone, Copy)]
pub struct Native;

impl Native {
    /// Whether this machine can show a dialog: always on Windows and macOS; on the rest, when a session bus is there
    /// for the desktop portal to be asked on.
    fn can_open() -> bool {
        Self::can_open_with(
            cfg!(any(target_os = "windows", target_os = "macos")),
            std::env::var_os("DBUS_SESSION_BUS_ADDRESS"),
            std::env::var_os("XDG_RUNTIME_DIR"),
        )
    }

    /// [`Native::can_open`] for a platform that always can, and the session bus address and runtime folder it found.
    fn can_open_with(
        always: bool,
        bus: Option<std::ffi::OsString>,
        runtime: Option<std::ffi::OsString>,
    ) -> bool {
        always
            || bus.is_some_and(|v| !v.is_empty())
            || runtime.is_some_and(|d| std::path::Path::new(&d).join("bus").exists())
    }

    /// The dialog for `ask`, built and not shown: its title, where it opens and the files it offers.
    fn dialog_for(ask: &Ask) -> rfd::FileDialog {
        let mut dialog = rfd::FileDialog::new().set_title(&ask.title);
        if let Some(start) = ask.start.as_ref().filter(|p| p.is_dir()) {
            dialog = dialog.set_directory(start);
        }
        match &ask.kind {
            Kind::Save {
                file_name,
                extensions,
            } => {
                dialog = dialog.set_file_name(file_name);
                if extensions.is_empty() {
                    dialog
                } else {
                    dialog.add_filter("Files", extensions)
                }
            }
            Kind::File { extensions } if !extensions.is_empty() => {
                dialog.add_filter("Files", extensions)
            }
            Kind::File { .. } | Kind::Folder => dialog,
        }
    }
}

impl Backend for Native {
    fn pick(&self, ask: &Ask) -> Reply {
        if !Self::can_open() {
            return Reply::Unavailable;
        }
        let dialog = Self::dialog_for(ask);
        // The only lines that show a window, and so the only ones no test runs: they wait for the person.
        let chosen = match ask.kind {
            Kind::Folder => dialog.pick_folder(),
            Kind::File { .. } => dialog.pick_file(),
            Kind::Save { .. } => dialog.save_file(),
        };
        chosen.map_or(Reply::Cancelled, Reply::Chosen)
    }

    fn available(&self) -> bool {
        Self::can_open()
    }
}

/// The backend a build without dialogs has: it says there is none.
#[derive(Debug, Default, Clone, Copy)]
pub struct Nothing;

impl Backend for Nothing {
    fn pick(&self, _: &Ask) -> Reply {
        Reply::Unavailable
    }

    fn available(&self) -> bool {
        false
    }
}

/// Where the open dialog is: waiting for the person, or answered and not collected yet.
#[derive(Debug)]
enum Progress {
    Waiting,
    Answered(Reply),
}

/// The dialog that was opened, for the button called `tag`.
struct Open {
    tag: String,
    state: Arc<Mutex<Progress>>,
    /// The answer was there when the frame began, so the page that asked had its frame to take it.
    stale: bool,
}

/// The open dialog, and the backend that opens the next.
pub struct Picker {
    backend: Arc<dyn Backend>,
    open: Option<Open>,
}

impl std::fmt::Debug for Picker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Picker")
            .field("open", &self.open.as_ref().map(|o| &o.tag))
            .finish_non_exhaustive()
    }
}

impl Default for Picker {
    /// No dialogs: a window that is not started by the real shell (a test, a fixture) never opens one.
    fn default() -> Picker {
        Picker::with(Arc::new(Nothing))
    }
}

impl Open {
    fn waiting(&self) -> bool {
        matches!(
            *self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
            Progress::Waiting
        )
    }
}

impl Picker {
    /// A picker that opens its dialogs with `backend`.
    pub fn with(backend: Arc<dyn Backend>) -> Picker {
        Picker {
            backend,
            open: None,
        }
    }

    /// The system dialogs.
    pub fn native() -> Picker {
        Picker::with(Arc::new(Native))
    }

    /// Whether a dialog can open at all.
    pub fn available(&self) -> bool {
        self.backend.available()
    }

    /// Whether a dialog is really open and waits for the person (it is modal: no second one starts). An answer
    /// nobody has taken yet does not count.
    pub fn is_open(&self) -> bool {
        self.open.as_ref().is_some_and(Open::waiting)
    }

    /// Whether the open dialog is the one `tag` asked for.
    pub fn is_open_for(&self, tag: &str) -> bool {
        self.open
            .as_ref()
            .is_some_and(|o| o.tag == tag && o.waiting())
    }

    /// Opens a dialog for the button called `tag`, on a thread of its own, and asks `repaint` for a frame when it is
    /// answered. Does nothing while a dialog is open; an answer that is still lying there is dropped.
    pub fn ask(&mut self, tag: &str, ask: Ask, repaint: Option<eframe::egui::Context>) {
        if self.is_open() {
            return;
        }
        let state = Arc::new(Mutex::new(Progress::Waiting));
        let (backend, slot) = (Arc::clone(&self.backend), Arc::clone(&state));
        std::thread::spawn(move || {
            let reply = backend.pick(&ask);
            *slot
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Progress::Answered(reply);
            if let Some(ctx) = repaint {
                ctx.request_repaint();
            }
        });
        self.open = Some(Open {
            tag: tag.to_owned(),
            state,
            stale: false,
        });
    }

    /// The answer to the dialog `tag` opened, once it is there; `None` while it is open, or when `tag` asked nothing.
    pub fn take(&mut self, tag: &str) -> Option<Reply> {
        let open = self.open.as_ref()?;
        if open.tag != tag {
            return None;
        }
        let mut state = open
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if matches!(*state, Progress::Waiting) {
            return None;
        }
        let answered = std::mem::replace(&mut *state, Progress::Waiting);
        drop(state);
        self.open = None;
        match answered {
            Progress::Answered(reply) => Some(reply),
            Progress::Waiting => None,
        }
    }

    /// The shell calls this when a frame begins: an answer that was already there and is still there at the end of the
    /// frame was left by a page that is not shown, and [`Picker::end_frame`] drops it.
    pub fn begin_frame(&mut self) {
        if let Some(open) = &mut self.open {
            open.stale = !open.waiting();
        }
    }

    /// The shell calls this when a frame ends: an answer nobody took in the frame after it came is dropped, so a page
    /// opened much later never applies it, and the next dialog is free to open.
    pub fn end_frame(&mut self) {
        if self.open.as_ref().is_some_and(|o| o.stale && !o.waiting()) {
            self.open = None;
        }
    }
}

/// A backend that answers what a test says, at once, and records what it was asked.
pub mod fake {
    use super::{Ask, Backend, Reply};
    use std::sync::{Condvar, Mutex};

    /// Waits until the dialog is answered: calls `open`, which runs a frame and says whether the dialog is still
    /// open. The answer comes from a thread of its own and is no job, so waiting for the jobs does not wait for it,
    /// and a fixed time is too short on a slow machine.
    ///
    /// # Panics
    /// When the dialog is still open after half a minute.
    pub fn until_answered(mut open: impl FnMut() -> bool) {
        let start = std::time::Instant::now();
        while open() {
            assert!(
                start.elapsed() < std::time::Duration::from_secs(30),
                "the dialog never answered"
            );
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    /// Answers with `reply` and keeps every question.
    #[derive(Debug)]
    pub struct Answers {
        reply: Reply,
        /// What it was asked.
        pub asked: Mutex<Vec<Ask>>,
        /// `Some(false)` holds the answer until [`Answers::release`].
        hold: Mutex<Option<bool>>,
        released: Condvar,
        /// Says a dialog can open although the answer is [`Reply::Unavailable`]: the dialog fails at the click.
        claims: bool,
    }

    impl Answers {
        /// A backend that always answers `reply`.
        pub fn new(reply: Reply) -> Answers {
            Answers {
                reply,
                asked: Mutex::new(Vec::new()),
                hold: Mutex::new(None),
                released: Condvar::new(),
                claims: false,
            }
        }

        /// A backend that says it can open a dialog and then cannot.
        pub fn failing_at_the_click() -> Answers {
            Answers {
                claims: true,
                ..Answers::new(Reply::Unavailable)
            }
        }

        /// A backend whose dialog stays open until [`Answers::release`]: the person has not answered yet.
        pub fn held(reply: Reply) -> Answers {
            let a = Answers::new(reply);
            *a.hold
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(false);
            a
        }

        /// The person answers.
        pub fn release(&self) {
            *self
                .hold
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(true);
            self.released.notify_all();
        }
    }

    impl Backend for Answers {
        fn pick(&self, ask: &Ask) -> Reply {
            self.asked
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(ask.clone());
            let mut hold = self
                .hold
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            while *hold == Some(false) {
                hold = self
                    .released
                    .wait(hold)
                    .unwrap_or_else(std::sync::PoisonError::into_inner);
            }
            self.reply.clone()
        }

        fn available(&self) -> bool {
            self.claims || self.reply != Reply::Unavailable
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fake::Answers;
    use super::*;

    fn wait(picker: &mut Picker, tag: &str) -> Reply {
        (0..500)
            .find_map(|_| {
                picker.take(tag).or_else(|| {
                    std::thread::sleep(std::time::Duration::from_millis(5));
                    None
                })
            })
            .expect("an answer")
    }

    fn answered(picker: &Picker) {
        (0..500)
            .find(|_| {
                std::thread::sleep(std::time::Duration::from_millis(5));
                !picker.is_open()
            })
            .expect("an answer");
    }

    #[test]
    fn a_machine_can_open_a_dialog_when_the_platform_always_can_or_a_session_bus_is_there() {
        use std::ffi::OsString;
        assert!(Native::can_open_with(true, None, None));
        assert!(Native::can_open_with(
            false,
            Some(OsString::from("unix:path=/x")),
            None
        ));
        assert!(!Native::can_open_with(false, Some(OsString::new()), None));
        assert!(!Native::can_open_with(
            false,
            None,
            Some(OsString::from("/no/such/dir"))
        ));
        let dir = std::env::temp_dir().join(format!("raul-picker-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert!(!Native::can_open_with(
            false,
            None,
            Some(dir.clone().into())
        ));
        std::fs::write(dir.join("bus"), b"").unwrap();
        assert!(Native::can_open_with(false, None, Some(dir.clone().into())));
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(Native.available(), Native::can_open());
    }

    #[test]
    fn the_dialogs_are_built_for_a_folder_and_for_a_file_without_showing_one() {
        let dir = std::env::temp_dir();
        let _ = Native::dialog_for(&Ask::folder("Pick", Some(dir.clone())));
        let _ = Native::dialog_for(&Ask::file("Pick", &["7z"], Some(dir)));
        let _ = Native::dialog_for(&Ask::file("Pick", &[], None));
    }

    #[test]
    fn a_picker_names_its_open_dialog_when_debugged() {
        let mut picker = Picker::with(Arc::new(Answers::held(Reply::Cancelled)));
        picker.ask("a", Ask::folder("Pick", None), None);
        assert!(format!("{picker:?}").contains("\"a\""));
    }

    #[test]
    fn a_chosen_path_comes_back_to_the_button_that_asked() {
        let backend = Arc::new(Answers::new(Reply::Chosen("/games/nv".into())));
        let mut picker = Picker::with(backend.clone());
        picker.ask("game", Ask::folder("Pick", None), None);
        assert_eq!(picker.take("other"), None);
        assert_eq!(wait(&mut picker, "game"), Reply::Chosen("/games/nv".into()));
        assert!(!picker.is_open());
        assert_eq!(backend.asked.lock().unwrap()[0].title, "Pick");
    }

    #[test]
    fn a_dialog_that_is_really_open_blocks_a_second_one() {
        let gate = Arc::new(Answers::held(Reply::Cancelled));
        let mut picker = Picker::with(gate.clone());
        picker.ask("a", Ask::file("File", &["zip"], None), None);
        picker.ask("b", Ask::folder("Folder", None), None);
        assert!(picker.is_open() && picker.is_open_for("a") && !picker.is_open_for("b"));
        gate.release();
        assert_eq!(wait(&mut picker, "a"), Reply::Cancelled);
    }

    #[test]
    fn an_answer_nobody_took_does_not_block_the_next_dialog_and_is_never_applied_later() {
        let mut picker = Picker::with(Arc::new(Answers::new(Reply::Chosen("/old".into()))));
        picker.ask("settings.game", Ask::folder("Pick", None), None);
        answered(&picker);
        // The page that asked was left: the frame that saw the answer waiting ends and drops it.
        picker.begin_frame();
        picker.end_frame();
        assert_eq!(picker.take("settings.game"), None, "not applied later");
        // Another page may open its own dialog at once.
        picker.ask("ttw.package", Ask::folder("Pick", None), None);
        assert_eq!(
            wait(&mut picker, "ttw.package"),
            Reply::Chosen("/old".into())
        );
    }

    #[test]
    fn an_answer_that_arrives_during_a_frame_is_kept_for_the_page_of_the_next() {
        let mut picker = Picker::with(Arc::new(Answers::new(Reply::Cancelled)));
        picker.begin_frame();
        picker.ask("a", Ask::folder("Pick", None), None);
        answered(&picker);
        picker.end_frame();
        assert_eq!(picker.take("a"), Some(Reply::Cancelled));
    }

    #[test]
    fn a_second_dialog_replaces_an_answer_left_lying_and_the_default_picker_has_none() {
        let mut picker = Picker::with(Arc::new(Answers::new(Reply::Cancelled)));
        picker.ask("a", Ask::folder("Pick", None), None);
        answered(&picker);
        picker.ask("b", Ask::folder("Pick", None), None);
        assert_eq!(picker.take("a"), None);
        assert_eq!(wait(&mut picker, "b"), Reply::Cancelled);
        let mut none = Picker::default();
        assert!(!none.available());
        none.ask("a", Ask::folder("Folder", None), None);
        assert_eq!(wait(&mut none, "a"), Reply::Unavailable);
        assert!(Picker::native().available() || !Native.available());
    }
}
