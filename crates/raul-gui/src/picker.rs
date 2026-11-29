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
use std::sync::Arc;
use std::sync::mpsc::{Receiver, channel};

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
        if cfg!(any(target_os = "windows", target_os = "macos")) {
            return true;
        }
        std::env::var_os("DBUS_SESSION_BUS_ADDRESS").is_some_and(|v| !v.is_empty())
            || std::env::var_os("XDG_RUNTIME_DIR")
                .is_some_and(|d| std::path::Path::new(&d).join("bus").exists())
    }
}

impl Backend for Native {
    fn pick(&self, ask: &Ask) -> Reply {
        if !Self::can_open() {
            return Reply::Unavailable;
        }
        let mut dialog = rfd::FileDialog::new().set_title(&ask.title);
        if let Some(start) = ask.start.as_ref().filter(|p| p.is_dir()) {
            dialog = dialog.set_directory(start);
        }
        let chosen = match &ask.kind {
            Kind::Folder => dialog.pick_folder(),
            Kind::File { extensions } => {
                if !extensions.is_empty() {
                    dialog = dialog.add_filter("Files", extensions);
                }
                dialog.pick_file()
            }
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

/// The open dialog, and the backend that opens the next.
pub struct Picker {
    backend: Arc<dyn Backend>,
    open: Option<(String, Receiver<Reply>)>,
}

impl std::fmt::Debug for Picker {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Picker")
            .field("open", &self.open.as_ref().map(|(tag, _)| tag))
            .finish_non_exhaustive()
    }
}

impl Default for Picker {
    /// No dialogs: a window that is not started by the real shell (a test, a fixture) never opens one.
    fn default() -> Picker {
        Picker::with(Arc::new(Nothing))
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

    /// Whether a dialog is open (it is modal: no second one starts).
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Whether the open dialog is the one `tag` asked for.
    pub fn is_open_for(&self, tag: &str) -> bool {
        self.open.as_ref().is_some_and(|(t, _)| t == tag)
    }

    /// Opens a dialog for the button called `tag`, on a thread of its own, and asks `repaint` for a frame when it is
    /// answered. Does nothing while a dialog is open.
    pub fn ask(&mut self, tag: &str, ask: Ask, repaint: Option<eframe::egui::Context>) {
        if self.open.is_some() {
            return;
        }
        let (tx, rx) = channel();
        let backend = Arc::clone(&self.backend);
        std::thread::spawn(move || {
            let reply = backend.pick(&ask);
            let _ = tx.send(reply);
            if let Some(ctx) = repaint {
                ctx.request_repaint();
            }
        });
        self.open = Some((tag.to_owned(), rx));
    }

    /// The answer to the dialog `tag` opened, once it is there; `None` while it is open, or when `tag` asked nothing.
    pub fn take(&mut self, tag: &str) -> Option<Reply> {
        let (open, rx) = self.open.as_ref()?;
        if open != tag {
            return None;
        }
        match rx.try_recv() {
            Ok(reply) => {
                self.open = None;
                Some(reply)
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => None,
            // The thread ended without answering: as if the person closed it.
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.open = None;
                Some(Reply::Cancelled)
            }
        }
    }
}

/// A backend that answers what a test says, at once, and records what it was asked.
pub mod fake {
    use super::{Ask, Backend, Reply};
    use std::sync::Mutex;

    /// Answers with `reply` and keeps every question.
    #[derive(Debug)]
    pub struct Answers {
        reply: Reply,
        /// What it was asked.
        pub asked: Mutex<Vec<Ask>>,
    }

    impl Answers {
        /// A backend that always answers `reply`.
        pub fn new(reply: Reply) -> Answers {
            Answers {
                reply,
                asked: Mutex::new(Vec::new()),
            }
        }
    }

    impl Backend for Answers {
        fn pick(&self, ask: &Ask) -> Reply {
            self.asked.lock().expect("asked").push(ask.clone());
            self.reply.clone()
        }

        fn available(&self) -> bool {
            self.reply != Reply::Unavailable
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fake::Answers;
    use super::*;

    fn wait(picker: &mut Picker, tag: &str) -> Reply {
        for _ in 0..500 {
            if let Some(r) = picker.take(tag) {
                return r;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("no answer");
    }

    #[test]
    fn a_chosen_path_comes_back_to_the_button_that_asked() {
        let backend = Arc::new(Answers::new(Reply::Chosen(PathBuf::from("/games/nv"))));
        let mut picker = Picker::with(backend.clone());
        picker.ask("game", Ask::folder("Pick", None), None);
        assert!(picker.is_open_for("game") && picker.is_open());
        assert_eq!(picker.take("other"), None);
        assert_eq!(wait(&mut picker, "game"), Reply::Chosen("/games/nv".into()));
        assert!(!picker.is_open());
        assert_eq!(backend.asked.lock().unwrap()[0].title, "Pick");
    }

    #[test]
    fn cancelling_is_an_answer_and_a_second_dialog_waits_for_the_first() {
        let mut picker = Picker::with(Arc::new(Answers::new(Reply::Cancelled)));
        picker.ask("a", Ask::file("File", &["zip"], None), None);
        picker.ask("b", Ask::folder("Folder", None), None);
        assert!(picker.is_open_for("a") && !picker.is_open_for("b"));
        assert_eq!(wait(&mut picker, "a"), Reply::Cancelled);
    }

    #[test]
    fn the_default_picker_has_no_dialog_and_says_so() {
        let mut picker = Picker::default();
        assert!(!picker.available());
        picker.ask("a", Ask::folder("Folder", None), None);
        assert_eq!(wait(&mut picker, "a"), Reply::Unavailable);
        assert!(Picker::native().available() || !Native.available());
    }
}
