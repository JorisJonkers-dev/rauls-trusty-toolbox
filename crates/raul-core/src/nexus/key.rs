// SPDX-License-Identifier: GPL-3.0-only
//! Where the Nexus API key lives, in the order it is looked up: the `NEXUS_API_KEY` environment variable, the OS
//! keyring (Secret Service on Linux, Credential Manager on Windows, Keychain on macOS), then a file in the
//! configuration folder that only the person can read. `settings.toml` never holds it.

use std::fmt;
use std::path::{Path, PathBuf};

/// The environment variable that overrides everything else; for CI and machines without a keyring.
pub const ENV_VAR: &str = "NEXUS_API_KEY";

/// The service name the keyring entry is stored under.
pub const KEYRING_SERVICE: &str = "dev.jorisjonkers.raul";

/// The keyring entry's user name.
pub const KEYRING_USER: &str = "nexus-api-key";

/// The fallback file's name in the configuration folder.
pub const FILE_NAME: &str = "nexus-api-key";
/// When this environment variable is set (to anything but empty), the OS keyring is never opened: every keyring call
/// answers that the keyring is unavailable. Test runs set it, so no test asks the OS for keychain access.
pub const NO_KEYRING_VAR: &str = "RAUL_NO_KEYRING";
/// Opens the OS keyring in a debug build, which otherwise leaves it closed.
pub const USE_KEYRING_VAR: &str = "RAUL_USE_KEYRING";

/// The first argument of a `raul` that a parent started and handed the key to: the key follows on standard input as one
/// line (an empty line says the parent has none). The flag holds no secret. A command run by hand has no such flag and
/// reads the keyring itself.
pub const KEY_ON_STDIN_FLAG: &str = "--key-on-stdin";

const MAX_LEN: usize = 512;

/// The API key. It has no `Display`, its `Debug` hides it, and it is compared and stored only through
/// [`Secret::expose`], so a stray `{:?}` or `{}` cannot leak it.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    /// A key from `text` (surrounding white space is trimmed).
    ///
    /// # Errors
    /// [`KeyError::Invalid`] when it is empty, too long, or holds a character that is not printable ASCII, or a
    /// quote or backslash: such a character cannot be part of a Nexus key and could break the header it is sent in.
    pub fn new(text: &str) -> Result<Secret, KeyError> {
        let text = text.trim();
        if text.is_empty() {
            return Err(KeyError::Invalid("the key is empty".into()));
        }
        if text.len() > MAX_LEN {
            return Err(KeyError::Invalid("the key is too long".into()));
        }
        if !text
            .bytes()
            .all(|b| b.is_ascii_graphic() && !matches!(b, b'"' | b'\'' | b'\\'))
        {
            return Err(KeyError::Invalid(
                "the key holds a character a Nexus key does not (a space, quote, backslash or non-ASCII character)"
                    .into(),
            ));
        }
        Ok(Secret(text.to_owned()))
    }

    /// The key itself. Use it only to hand it to the transport or a store.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret([redacted])")
    }
}

/// Why the key could not be read or stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum KeyError {
    /// The store cannot be used here (no Secret Service running, a locked keychain, a file that cannot be written).
    Unavailable(String),
    /// The key text is not a usable key.
    Invalid(String),
}

impl fmt::Display for KeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            KeyError::Unavailable(why) | KeyError::Invalid(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for KeyError {}

/// Where a key was found, or stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeySource {
    /// The `NEXUS_API_KEY` environment variable.
    Env,
    /// The OS keyring.
    Keyring,
    /// The fallback file.
    File,
}

impl KeySource {
    /// A phrase for the person.
    #[must_use]
    pub fn describe(self) -> &'static str {
        match self {
            KeySource::Env => "the NEXUS_API_KEY environment variable",
            KeySource::Keyring => "the operating system's keyring",
            KeySource::File => "the key file in the configuration folder",
        }
    }
}

/// One place a key can be kept.
pub trait KeyStore {
    /// The stored key, or `None` when there is none.
    ///
    /// # Errors
    /// [`KeyError::Unavailable`] when the store cannot be reached or its content is not a key.
    fn get(&self) -> Result<Option<Secret>, KeyError>;
    /// Stores `secret`, replacing any earlier one.
    ///
    /// # Errors
    /// [`KeyError::Unavailable`] when the store cannot be written.
    fn set(&self, secret: &Secret) -> Result<(), KeyError>;
    /// Removes the stored key; having none is fine.
    ///
    /// # Errors
    /// [`KeyError::Unavailable`] when the store cannot be reached.
    fn clear(&self) -> Result<(), KeyError>;
}

/// Whether the OS keyring stays closed: [`NO_KEYRING_VAR`] closes it, and a debug build (tests and
/// development runs) keeps it closed unless [`USE_KEYRING_VAR`] opens it.
fn keyring_switched_off() -> bool {
    let set = |name: &str| std::env::var_os(name).is_some_and(|v| !v.is_empty());
    set(NO_KEYRING_VAR) || (cfg!(debug_assertions) && !set(USE_KEYRING_VAR))
}

/// The OS keyring.
///
/// The keyring is read at most once per process: the answer is kept in memory (see [`CachedStore`]) and every later
/// read returns it. On macOS each read of the Keychain item can ask the person to allow it, and the window reads the
/// key's status on every page that shows it, so without the cache the person was asked again and again. A save or a
/// removal goes to the keyring and updates the kept answer.
#[derive(Debug, Default, Clone, Copy)]
pub struct KeyringStore;

/// What the parent process handed over, set once before the keyring is first used (see [`hand_over`]).
static HANDED: std::sync::OnceLock<Option<Secret>> = std::sync::OnceLock::new();

/// Hands this process the key its parent already holds (`None`: the parent has none), so the keyring is never opened
/// here: [`KeyringStore`] answers with it. Returns `false` when the keyring was already used or a key was already
/// handed over, and then nothing changes.
pub fn hand_over(answer: Option<Secret>) -> bool {
    if KeyringStore::used() {
        return false;
    }
    HANDED.set(answer).is_ok()
}

/// What a parent writes to a child's standard input to hand it the key: the key and a newline, or just a newline.
#[must_use]
pub fn handoff_bytes(answer: Option<&Secret>) -> Vec<u8> {
    let mut bytes = answer.map_or_else(Vec::new, |s| s.expose().as_bytes().to_vec());
    bytes.push(b'\n');
    bytes
}

/// Reads what [`handoff_bytes`] wrote: one line, the key or nothing.
///
/// # Errors
/// [`KeyError::Unavailable`] when standard input cannot be read, [`KeyError::Invalid`] when the line is not a key.
pub fn read_handoff(input: &mut dyn std::io::BufRead) -> Result<Option<Secret>, KeyError> {
    let mut line = String::new();
    input
        .read_line(&mut line)
        .map_err(|e| KeyError::Unavailable(format!("the handed-over key cannot be read: {e}")))?;
    if line.trim().is_empty() {
        return Ok(None);
    }
    Secret::new(&line).map(Some)
}

impl KeyringStore {
    fn slot() -> &'static std::sync::OnceLock<CachedStore<OsKeyring>> {
        static CACHE: std::sync::OnceLock<CachedStore<OsKeyring>> = std::sync::OnceLock::new();
        &CACHE
    }

    fn used() -> bool {
        Self::slot().get().is_some()
    }

    fn cached() -> &'static CachedStore<OsKeyring> {
        Self::slot().get_or_init(|| match HANDED.get() {
            Some(answer) => CachedStore::preloaded(OsKeyring, answer.clone()),
            None => CachedStore::new(OsKeyring),
        })
    }
}

impl KeyStore for KeyringStore {
    fn get(&self) -> Result<Option<Secret>, KeyError> {
        Self::cached().get()
    }

    fn set(&self, secret: &Secret) -> Result<(), KeyError> {
        Self::cached().set(secret)
    }

    fn clear(&self) -> Result<(), KeyError> {
        Self::cached().clear()
    }
}

/// A store whose first answer is kept: [`KeyStore::get`] reaches the inner store once, and later reads return the same
/// answer, a failure included (a keychain the person did not allow is not asked again in the same run). A successful
/// [`KeyStore::set`] or [`KeyStore::clear`] replaces the kept answer.
#[derive(Debug)]
pub struct CachedStore<S> {
    inner: S,
    kept: std::sync::Mutex<Option<Result<Option<Secret>, KeyError>>>,
}

impl<S: KeyStore> CachedStore<S> {
    /// `inner`, not read yet.
    pub fn new(inner: S) -> CachedStore<S> {
        CachedStore {
            inner,
            kept: std::sync::Mutex::new(None),
        }
    }

    /// `inner` with the answer already known: [`KeyStore::get`] returns it and never reads `inner`, which is how a
    /// child process uses the key its parent read.
    pub fn preloaded(inner: S, answer: Option<Secret>) -> CachedStore<S> {
        CachedStore {
            inner,
            kept: std::sync::Mutex::new(Some(Ok(answer))),
        }
    }

    fn kept(&self) -> std::sync::MutexGuard<'_, Option<Result<Option<Secret>, KeyError>>> {
        self.kept
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

impl<S: KeyStore> KeyStore for CachedStore<S> {
    fn get(&self) -> Result<Option<Secret>, KeyError> {
        let mut kept = self.kept();
        kept.get_or_insert_with(|| self.inner.get()).clone()
    }

    fn set(&self, secret: &Secret) -> Result<(), KeyError> {
        let mut kept = self.kept();
        self.inner.set(secret)?;
        *kept = Some(Ok(Some(secret.clone())));
        Ok(())
    }

    fn clear(&self) -> Result<(), KeyError> {
        let mut kept = self.kept();
        self.inner.clear()?;
        *kept = Some(Ok(None));
        Ok(())
    }
}

/// The OS keyring itself, read on every call; [`KeyringStore`] reads it through a [`CachedStore`].
#[derive(Debug, Default, Clone, Copy)]
struct OsKeyring;

impl OsKeyring {
    fn entry() -> Result<keyring::Entry, KeyError> {
        if keyring_switched_off() {
            return Err(KeyError::Unavailable(format!(
                "the keyring is closed by {NO_KEYRING_VAR}, or in a debug build without {USE_KEYRING_VAR}=1"
            )));
        }
        keyring::Entry::new(KEYRING_SERVICE, KEYRING_USER)
            .map_err(|e| KeyError::Unavailable(format!("the keyring cannot be used: {e}")))
    }
}

impl KeyStore for OsKeyring {
    fn get(&self) -> Result<Option<Secret>, KeyError> {
        match Self::entry()?.get_password() {
            Ok(text) => Secret::new(&text).map(Some),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(KeyError::Unavailable(format!(
                "the keyring cannot be read: {e}"
            ))),
        }
    }

    fn set(&self, secret: &Secret) -> Result<(), KeyError> {
        Self::entry()?
            .set_password(secret.expose())
            .map_err(|e| KeyError::Unavailable(format!("the keyring cannot be written: {e}")))
    }

    fn clear(&self) -> Result<(), KeyError> {
        match Self::entry()?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(KeyError::Unavailable(format!(
                "the keyring cannot be cleared: {e}"
            ))),
        }
    }
}

/// The fallback file: readable and writable by the person only (mode 0600 on Unix; on Windows it lives in the
/// person's own `%APPDATA%` folder, which other accounts cannot read).
#[derive(Debug, Clone)]
pub struct FileStore {
    path: PathBuf,
}

impl FileStore {
    /// The key file at `path`.
    #[must_use]
    pub fn at(path: impl Into<PathBuf>) -> FileStore {
        FileStore { path: path.into() }
    }

    /// The key file in the configuration folder `folder`.
    #[must_use]
    pub fn in_folder(folder: &Path) -> FileStore {
        FileStore::at(folder.join(FILE_NAME))
    }

    /// Where the file is.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }

    fn io(&self, what: &str, e: &std::io::Error) -> KeyError {
        KeyError::Unavailable(format!("{what} {}: {e}", self.path.display()))
    }
}

impl KeyStore for FileStore {
    fn get(&self) -> Result<Option<Secret>, KeyError> {
        match std::fs::read_to_string(&self.path) {
            Ok(text) => Secret::new(&text).map(Some),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(self.io("cannot read", &e)),
        }
    }

    fn set(&self, secret: &Secret) -> Result<(), KeyError> {
        use std::io::Write;
        let dir = self.path.parent().unwrap_or_else(|| Path::new("."));
        std::fs::create_dir_all(dir).map_err(|e| self.io("cannot create the folder of", &e))?;
        // Written under a temporary name that already has the right mode, then renamed over the file: the key is
        // never on disk with wider permissions than the person's own.
        let temp = self.path.with_extension("tmp");
        let _ = std::fs::remove_file(&temp);
        let mut options = std::fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options
            .open(&temp)
            .map_err(|e| self.io("cannot write", &e))?;
        file.write_all(secret.expose().as_bytes())
            .and_then(|()| file.write_all(b"\n"))
            .and_then(|()| file.sync_all())
            .map_err(|e| self.io("cannot write", &e))?;
        drop(file);
        std::fs::rename(&temp, &self.path).map_err(|e| {
            let _ = std::fs::remove_file(&temp);
            self.io("cannot write", &e)
        })
    }

    fn clear(&self) -> Result<(), KeyError> {
        match std::fs::remove_file(&self.path) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(self.io("cannot remove", &e)),
        }
    }
}

/// The key to use: the environment variable `env` when it is set and not blank, else the keyring, else the file.
/// A keyring that cannot be reached is skipped (that is what the file is for); an unreadable file is an error.
///
/// # Errors
/// [`KeyError::Invalid`] when the environment variable holds something that is not a key, and
/// [`KeyError::Unavailable`] when the file cannot be read.
pub fn resolve(
    env: Option<&str>,
    keyring: &dyn KeyStore,
    file: &dyn KeyStore,
) -> Result<Option<(Secret, KeySource)>, KeyError> {
    if let Some(text) = env.filter(|t| !t.trim().is_empty()) {
        return Secret::new(text)
            .map(|s| Some((s, KeySource::Env)))
            .map_err(|e| KeyError::Invalid(format!("{ENV_VAR}: {e}")));
    }
    if let Ok(Some(secret)) = keyring.get() {
        return Ok(Some((secret, KeySource::Keyring)));
    }
    Ok(file.get()?.map(|s| (s, KeySource::File)))
}

#[cfg(test)]
pub(crate) mod fake {
    use super::*;
    use std::cell::RefCell;

    /// A store in memory; `broken` makes every call fail like a keyring with no Secret Service.
    #[derive(Default)]
    pub struct MemoryStore {
        pub value: RefCell<Option<Secret>>,
        pub broken: bool,
    }

    impl KeyStore for MemoryStore {
        fn get(&self) -> Result<Option<Secret>, KeyError> {
            if self.broken {
                return Err(KeyError::Unavailable("no secret service".into()));
            }
            Ok(self.value.borrow().clone())
        }
        fn set(&self, secret: &Secret) -> Result<(), KeyError> {
            if self.broken {
                return Err(KeyError::Unavailable("no secret service".into()));
            }
            *self.value.borrow_mut() = Some(secret.clone());
            Ok(())
        }
        fn clear(&self) -> Result<(), KeyError> {
            if self.broken {
                return Err(KeyError::Unavailable("no secret service".into()));
            }
            *self.value.borrow_mut() = None;
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::fake::MemoryStore;

    #[test]
    fn the_switch_keeps_the_keyring_closed() {
        // Tests run as a debug build, so this never asks the OS for keychain access.
        assert!(keyring_switched_off());
        let err = KeyringStore.get().unwrap_err();
        assert!(
            matches!(err, KeyError::Unavailable(ref why) if why.contains(NO_KEYRING_VAR)),
            "{err:?}"
        );
        assert!(KeyringStore.clear().is_err());
    }
    use super::*;

    /// A store that counts how often it is read, like a keychain that asks the person each time.
    #[derive(Default)]
    struct Counting {
        store: MemoryStore,
        reads: std::cell::Cell<usize>,
    }

    impl KeyStore for Counting {
        fn get(&self) -> Result<Option<Secret>, KeyError> {
            self.reads.set(self.reads.get() + 1);
            self.store.get()
        }
        fn set(&self, secret: &Secret) -> Result<(), KeyError> {
            self.store.set(secret)
        }
        fn clear(&self) -> Result<(), KeyError> {
            self.store.clear()
        }
    }

    #[test]
    fn the_cached_store_reads_its_store_once() {
        let inner = Counting::default();
        *inner.store.value.borrow_mut() = Some(secret("k1"));
        let cached = CachedStore::new(inner);
        for _ in 0..5 {
            assert_eq!(cached.get().unwrap(), Some(secret("k1")));
        }
        assert_eq!(cached.inner.reads.get(), 1);
    }

    #[test]
    fn a_save_and_a_removal_update_the_kept_answer_without_reading_again() {
        let cached = CachedStore::new(Counting::default());
        assert_eq!(cached.get().unwrap(), None);
        cached.set(&secret("k2")).unwrap();
        assert_eq!(cached.get().unwrap(), Some(secret("k2")));
        assert_eq!(
            cached.inner.store.value.borrow().clone(),
            Some(secret("k2"))
        );
        cached.clear().unwrap();
        assert_eq!(cached.get().unwrap(), None);
        assert_eq!(cached.inner.reads.get(), 1);
    }

    /// A store that must never be reached.
    struct Panicking;

    impl KeyStore for Panicking {
        fn get(&self) -> Result<Option<Secret>, KeyError> {
            panic!("the keyring was read");
        }
        fn set(&self, _: &Secret) -> Result<(), KeyError> {
            Ok(())
        }
        fn clear(&self) -> Result<(), KeyError> {
            Ok(())
        }
    }

    #[test]
    fn a_child_given_the_key_on_stdin_never_reads_the_keyring() {
        let bytes = handoff_bytes(Some(&secret("handed-key")));
        assert!(!String::from_utf8_lossy(&bytes).contains(' '));
        let handed = read_handoff(&mut bytes.as_slice()).unwrap();
        assert_eq!(handed, Some(secret("handed-key")));
        let store = CachedStore::preloaded(Panicking, handed);
        let file = MemoryStore::default();
        for _ in 0..3 {
            let (s, source) = resolve(None, &store, &file).unwrap().unwrap();
            assert_eq!((s.expose(), source), ("handed-key", KeySource::Keyring));
        }
    }

    #[test]
    fn a_parent_without_a_key_hands_over_nothing_and_the_child_does_not_ask_the_keyring() {
        let bytes = handoff_bytes(None);
        assert_eq!(bytes, b"\n");
        let handed = read_handoff(&mut bytes.as_slice()).unwrap();
        assert_eq!(handed, None);
        let store = CachedStore::preloaded(Panicking, handed);
        assert_eq!(store.get().unwrap(), None);
        assert_eq!(read_handoff(&mut &b""[..]).unwrap(), None);
    }

    #[test]
    fn a_handed_line_that_is_not_a_key_is_refused_without_echoing_it() {
        let err = read_handoff(&mut &b"has space\n"[..]).unwrap_err();
        assert!(matches!(err, KeyError::Invalid(_)));
        assert!(!err.to_string().contains("has space"));
    }

    #[test]
    fn a_handed_key_stays_redacted() {
        let key = secret("handed-key");
        let out = crate::nexus::redact::redact("curl: bad header handed-key", Some(&key));
        assert!(!out.contains("handed-key"), "{out}");
        assert!(!format!("{key:?}").contains("handed-key"));
    }

    #[test]
    fn a_key_handed_over_after_the_keyring_was_used_is_ignored() {
        // The test build keeps the keyring closed, but the first use still fills the process-wide slot.
        let _ = KeyringStore.get();
        assert!(!hand_over(Some(secret("late"))));
    }

    #[test]
    fn a_failed_read_is_kept_and_a_failed_save_keeps_the_answer() {
        let cached = CachedStore::new(Counting {
            store: MemoryStore {
                broken: true,
                ..MemoryStore::default()
            },
            ..Counting::default()
        });
        assert!(cached.get().is_err());
        assert!(cached.get().is_err());
        assert_eq!(cached.inner.reads.get(), 1);
        assert!(cached.set(&secret("k3")).is_err());
        assert!(cached.clear().is_err());
        assert!(cached.get().is_err());
        assert_eq!(cached.inner.reads.get(), 1);
    }

    fn secret(text: &str) -> Secret {
        Secret::new(text).unwrap()
    }

    #[test]
    fn a_secret_never_prints_itself() {
        let s = secret("abc123==");
        assert!(!format!("{s:?}").contains("abc123"));
    }

    #[test]
    fn text_that_cannot_be_a_key_is_refused() {
        for bad in [
            "",
            "  ",
            "a b",
            "a\"b",
            "a\\b",
            "a\nb",
            "kéy",
            &"x".repeat(600),
        ] {
            assert!(Secret::new(bad).is_err(), "{bad:?}");
        }
        assert_eq!(
            Secret::new("  key-1_2+3/4=\n").unwrap().expose(),
            "key-1_2+3/4="
        );
    }

    #[test]
    fn the_environment_wins_over_the_keyring_and_the_keyring_over_the_file() {
        let keyring = MemoryStore::default();
        let file = MemoryStore::default();
        *keyring.value.borrow_mut() = Some(secret("fromkeyring"));
        *file.value.borrow_mut() = Some(secret("fromfile"));
        let (s, source) = resolve(Some("fromenv"), &keyring, &file).unwrap().unwrap();
        assert_eq!((s.expose(), source), ("fromenv", KeySource::Env));
        let (s, source) = resolve(None, &keyring, &file).unwrap().unwrap();
        assert_eq!((s.expose(), source), ("fromkeyring", KeySource::Keyring));
        *keyring.value.borrow_mut() = None;
        let (s, source) = resolve(Some("  "), &keyring, &file).unwrap().unwrap();
        assert_eq!((s.expose(), source), ("fromfile", KeySource::File));
    }

    #[test]
    fn a_keyring_that_cannot_be_reached_falls_back_to_the_file() {
        let keyring = MemoryStore {
            broken: true,
            ..MemoryStore::default()
        };
        let file = MemoryStore::default();
        assert_eq!(resolve(None, &keyring, &file).unwrap(), None);
        *file.value.borrow_mut() = Some(secret("fromfile"));
        assert_eq!(
            resolve(None, &keyring, &file).unwrap().unwrap().1,
            KeySource::File
        );
    }

    #[test]
    fn a_blank_or_invalid_environment_variable_is_not_silently_replaced() {
        let none = MemoryStore::default();
        assert!(resolve(Some("has space"), &none, &none).is_err());
    }

    #[test]
    fn the_key_file_is_written_for_the_person_only_and_read_back() {
        let dir = std::env::temp_dir().join(format!("raul-keyfile-{}", std::process::id()));
        let store = FileStore::in_folder(&dir);
        assert_eq!(store.get().unwrap(), None);
        store.set(&secret("first")).unwrap();
        store.set(&secret("second")).unwrap();
        assert_eq!(store.get().unwrap().unwrap().expose(), "second");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(store.path())
                .unwrap()
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        store.clear().unwrap();
        store.clear().unwrap();
        assert_eq!(store.get().unwrap(), None);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
