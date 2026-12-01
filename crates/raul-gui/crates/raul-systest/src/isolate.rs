// SPDX-License-Identifier: GPL-3.0-only
//! Runs a system test in a child process with a sandbox for its home, and proves the person's real folders were not
//! touched.
//!
//! The Toolbox reads its configuration, data and run log from `HOME`, the XDG folders and `RAUL_CONFIG_DIR` /
//! `RAUL_DATA_DIR`. Rust forbids changing the environment of a running process safely, so each test body runs in a
//! child process that is the same test binary, filtered to the test's own name, with those variables set to a sandbox.
//! The parent records the real Toolbox folders before the child starts and again after it ends; a difference is a
//! failure, because it means a test wrote where it must not.
//!
//! The child is told it is one by `RAUL_SYSTEST_CHILD`, which holds the key the test passed. A child runs only the body
//! whose key matches, so the other tests of the binary return at once.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::SystemTime;

/// The variable that tells a child process which test body to run.
pub const CHILD_VAR: &str = "RAUL_SYSTEST_CHILD";
/// The variable that gives the child its sandbox root.
pub const SANDBOX_VAR: &str = "RAUL_SYSTEST_SANDBOX";
/// The file a child writes when its body has finished, so the parent knows the body ran and did not just pass.
const RAN: &str = "body-finished";

/// The folders of one test run. Everything under [`Sandbox::root`] belongs to the test.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sandbox {
    root: PathBuf,
}

impl Sandbox {
    fn new(root: PathBuf) -> Sandbox {
        Sandbox { root }
    }

    /// The sandbox of a child process, read from the environment the parent set.
    ///
    /// # Panics
    /// When the child was not started by [`run`].
    #[must_use]
    pub fn from_env() -> Sandbox {
        let root = std::env::var_os(SANDBOX_VAR)
            .map(PathBuf::from)
            .expect("the sandbox is set by raul_systest::isolate::run");
        Sandbox::new(root)
    }

    /// The sandbox folder; removed when the run passes.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The `HOME` of the run. Nothing of the person's is under it.
    #[must_use]
    pub fn home(&self) -> PathBuf {
        self.root.join("home")
    }

    /// A folder for the test's own files: the game copies, storage, downloads, masterlists.
    #[must_use]
    pub fn work(&self) -> PathBuf {
        self.root.join("work")
    }

    /// The Toolbox configuration folder (`RAUL_CONFIG_DIR`).
    #[must_use]
    pub fn config_dir(&self) -> PathBuf {
        self.root.join("config")
    }

    /// The Toolbox data folder (`RAUL_DATA_DIR`).
    #[must_use]
    pub fn data_dir(&self) -> PathBuf {
        self.root.join("data")
    }

    fn env(&self) -> Vec<(&'static str, PathBuf)> {
        let home = self.home();
        vec![
            ("HOME", home.clone()),
            ("XDG_CONFIG_HOME", home.join(".config")),
            ("XDG_DATA_HOME", home.join(".local/share")),
            ("XDG_STATE_HOME", home.join(".local/state")),
            ("XDG_CACHE_HOME", home.join(".cache")),
            ("APPDATA", home.join("AppData/Roaming")),
            ("LOCALAPPDATA", home.join("AppData/Local")),
            ("RAUL_CONFIG_DIR", self.config_dir()),
            ("RAUL_DATA_DIR", self.data_dir()),
            (SANDBOX_VAR, self.root.clone()),
        ]
    }
}

/// The Toolbox's folders under a home folder, on every platform the Toolbox runs on.
#[must_use]
pub fn real_folders(home: &Path) -> Vec<PathBuf> {
    vec![
        home.join(".config/raul"),
        home.join(".local/share/raul"),
        home.join(".local/state/raul"),
        home.join("Library/Application Support/raul"),
        home.join("Library/Logs/raul"),
        home.join("AppData/Roaming/raul"),
        home.join("AppData/Local/raul"),
    ]
}

/// What a folder holds: every file with its size and modification time, and every folder. An absent folder is empty.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot(BTreeMap<String, (u64, Option<SystemTime>)>);

impl Snapshot {
    /// The snapshot of `folder` and everything under it.
    #[must_use]
    pub fn of(folder: &Path) -> Snapshot {
        let mut out = BTreeMap::new();
        walk(folder, folder, &mut out);
        Snapshot(out)
    }

    /// Whether nothing is recorded (the folder is absent or empty).
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

fn walk(base: &Path, dir: &Path, out: &mut BTreeMap<String, (u64, Option<SystemTime>)>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        let key = path
            .strip_prefix(base)
            .unwrap_or(&path)
            .to_string_lossy()
            .into_owned();
        out.insert(key, (meta.len(), meta.modified().ok()));
        if meta.is_dir() {
            walk(base, &path, out);
        }
    }
}

/// The real Toolbox folders of `home` and what they held: the record a run is checked against.
#[derive(Debug)]
pub struct RealFolders {
    folders: Vec<(PathBuf, Snapshot)>,
}

impl RealFolders {
    /// Records the Toolbox folders under the `HOME` of this process.
    #[must_use]
    pub fn record() -> RealFolders {
        std::env::var_os("HOME").map_or(
            RealFolders {
                folders: Vec::new(),
            },
            |home| Self::record_under(Path::new(&home)),
        )
    }

    /// Records the Toolbox folders under `home`, which a test passes as a folder of its own to exercise the check.
    #[must_use]
    pub fn record_under(home: &Path) -> RealFolders {
        let folders = real_folders(home)
            .into_iter()
            .map(|f| {
                let snap = Snapshot::of(&f);
                (f, snap)
            })
            .collect();
        RealFolders { folders }
    }

    /// Checks the folders are as recorded.
    ///
    /// # Errors
    /// The folders that changed since [`RealFolders::record`], by name.
    pub fn untouched(&self) -> Result<(), String> {
        let changed: Vec<String> = self
            .folders
            .iter()
            .filter(|(folder, before)| Snapshot::of(folder) != *before)
            .map(|(folder, _)| folder.display().to_string())
            .collect();
        if changed.is_empty() {
            Ok(())
        } else {
            Err(format!(
                "the run touched the person's Toolbox folders: {}",
                changed.join(", ")
            ))
        }
    }
}

/// Runs `body` in a sandbox, in a child process, and fails the calling test unless it ran and passed and the person's
/// real Toolbox folders are as they were.
///
/// `key` names the test: it must be a substring of the test's name (the child runs the test binary filtered to it).
/// In the child, `body` receives the [`Sandbox`]; in the parent, this returns once the child has passed.
///
/// # Panics
/// When the child fails, does not run `body`, or the real Toolbox folders changed.
pub fn run(key: &str, body: impl FnOnce(&Sandbox)) {
    if let Some(child) = std::env::var_os(CHILD_VAR) {
        if child == key {
            let sandbox = Sandbox::from_env();
            body(&sandbox);
            std::fs::write(sandbox.root().join(RAN), key).expect("mark the body finished");
        }
        return;
    }
    let real = RealFolders::record();
    let root = std::env::temp_dir().join(format!("raul-systest-{key}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let sandbox = Sandbox::new(root.clone());
    for folder in [
        sandbox.home(),
        sandbox.work(),
        sandbox.config_dir(),
        sandbox.data_dir(),
    ] {
        std::fs::create_dir_all(&folder).expect("create the sandbox");
    }
    let exe = std::env::current_exe().expect("the test binary");
    #[allow(
        clippy::disallowed_methods,
        reason = "the test binary runs itself as a sandboxed child (ADR-0007 guard entry)"
    )]
    let mut command = Command::new(exe);
    command
        .arg(key)
        .arg("--test-threads=1")
        .arg("--nocapture")
        .env(CHILD_VAR, key)
        .env("RAUL_NO_KEYRING", "1");
    for (name, value) in sandbox.env() {
        command.env(name, value);
    }
    let output = command.output().expect("start the test child");
    let text = format!(
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let ran = root.join(RAN).exists();
    real.untouched().unwrap_or_else(|why| panic!("{why}"));
    assert!(
        output.status.success() && ran,
        "system test `{key}` failed (sandbox kept at {}):\n{text}",
        root.display()
    );
    if std::env::var_os("RAUL_SYSTEST_VERBOSE").is_some() {
        eprintln!(
            "{text}
sandbox kept at {}",
            root.display()
        );
        return;
    }
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_real_folders_are_the_toolbox_folders_under_home() {
        let folders = real_folders(Path::new("/h"));
        assert!(folders.contains(&PathBuf::from("/h/.config/raul")));
        assert!(folders.contains(&PathBuf::from("/h/Library/Application Support/raul")));
    }

    #[test]
    fn a_write_under_the_recorded_home_is_reported_by_name() {
        let home = std::env::temp_dir().join(format!("raul-guard-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        let config = home.join(".config/raul");
        std::fs::create_dir_all(&config).unwrap();
        let real = RealFolders::record_under(&home);
        assert!(real.untouched().is_ok(), "nothing written yet");
        std::fs::write(config.join("config.toml"), "x").unwrap();
        let why = real.untouched().unwrap_err();
        assert!(why.contains(".config/raul"), "{why}");
        let _ = std::fs::remove_dir_all(&home);
    }

    #[test]
    fn a_missing_folder_has_an_empty_snapshot() {
        assert!(Snapshot::of(Path::new("/this/does/not/exist/raul")).is_empty());
    }
}
