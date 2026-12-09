// SPDX-License-Identifier: GPL-3.0-only
//! Children that end with the window that started them (#989). The window records its own process id with
//! [`become_owner`]; every program the runner starts gets it in [`OWNER_ENV`], and the programs that are `raul`
//! itself call [`exit_with_owner`] first thing: a thread there checks once a second that the owner still runs and,
//! when it does not (it quit, crashed or was killed with `kill -9`), ends the process group of its own and exits. The
//! game and a job's helpers therefore never outlive the window, whatever way it went. The Toolbox forbids `unsafe`, so
//! this is a check of the owner and not `PR_SET_PDEATHSIG` or a Windows job object.

use std::process::{Command, Stdio};
use std::sync::OnceLock;
use std::time::Duration;

/// The environment variable that carries the owner's process id down a tree of programs.
pub const OWNER_ENV: &str = "RAUL_DIE_WITH";

/// How often a child checks that its owner runs.
const CHECK_EVERY: Duration = Duration::from_secs(1);

static OWNER: OnceLock<u32> = OnceLock::new();

/// The window calls this once at start: the programs it starts end when this process does.
pub fn become_owner() {
    let _ = OWNER.set(std::process::id());
}

/// The owner the programs started by this process are tied to: this process when it called [`become_owner`], else
/// the one it was started with.
fn owner() -> Option<u32> {
    OWNER.get().copied().or_else(inherited)
}

/// The owner this process was started with, if any.
fn inherited() -> Option<u32> {
    std::env::var(OWNER_ENV).ok()?.parse().ok()
}

/// Ties `command` to the owner, when there is one. The runner scrubs the environment, so it is set on purpose.
pub(crate) fn tie(command: &mut Command) {
    if let Some(owner) = owner() {
        command.env(OWNER_ENV, owner.to_string());
    }
}

/// Whether the process `pid` runs.
#[cfg(unix)]
fn alive(pid: u32) -> bool {
    crate::runner::count_started();
    #[allow(clippy::disallowed_methods)]
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_or(true, |s| s.success())
}

/// Whether the process `pid` runs.
#[cfg(windows)]
fn alive(pid: u32) -> bool {
    crate::runner::count_started();
    #[allow(clippy::disallowed_methods)]
    Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/NH"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_or(true, |o| {
            String::from_utf8_lossy(&o.stdout).contains(&pid.to_string())
        })
}

/// Calls `gone` once `owner` does not run any more, checking every `every`. Returns the thread's handle.
pub(crate) fn watch<F>(owner: u32, every: Duration, gone: F) -> std::thread::JoinHandle<()>
where
    F: FnOnce() + Send + 'static,
{
    std::thread::spawn(move || {
        while alive(owner) {
            std::thread::sleep(every);
        }
        gone();
    })
}

/// Ends this process and the process group it leads (the programs it started), asking first and forcing after a
/// moment.
fn end_everything() -> ! {
    let me = std::process::id();
    crate::stream::signal_group(me, false);
    std::thread::sleep(Duration::from_millis(300));
    crate::stream::signal_group(me, true);
    std::process::exit(143);
}

/// A program that is `raul` itself calls this first thing: when it was started by a window ([`OWNER_ENV`] is set), it
/// ends itself and its group when that window is gone. Does nothing otherwise.
pub fn exit_with_owner() {
    if let Some(owner) = inherited().filter(|o| *o != std::process::id()) {
        let _ = watch(owner, CHECK_EVERY, || end_everything());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    #[test]
    fn the_watch_calls_back_once_the_owner_is_gone() {
        #[allow(clippy::disallowed_methods)]
        let mut owner = Command::new(if cfg!(windows) { "ping" } else { "sleep" })
            .args(if cfg!(windows) {
                vec!["-n", "60", "127.0.0.1"]
            } else {
                vec!["60"]
            })
            .stdout(Stdio::null())
            .spawn()
            .expect("an owner");
        let (tx, rx) = mpsc::channel();
        let _ = watch(owner.id(), Duration::from_millis(20), move || {
            let _ = tx.send(());
        });
        assert!(
            rx.recv_timeout(Duration::from_millis(300)).is_err(),
            "it does not call back while the owner runs"
        );
        owner.kill().expect("kill");
        owner.wait().expect("reap");
        assert!(
            rx.recv_timeout(Duration::from_secs(10)).is_ok(),
            "it calls back when the owner is gone"
        );
    }

    #[test]
    fn a_command_is_tied_to_the_owner_this_process_has() {
        let mut command = {
            #[allow(clippy::disallowed_methods)]
            Command::new("true")
        };
        tie(&mut command);
        let tied = command
            .get_envs()
            .find(|(k, _)| *k == OWNER_ENV)
            .and_then(|(_, v)| v)
            .map(|v| v.to_string_lossy().into_owned());
        assert_eq!(tied, owner().map(|o| o.to_string()));
    }
}
