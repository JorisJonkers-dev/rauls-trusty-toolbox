// SPDX-License-Identifier: GPL-3.0-only
//! Entry point of the release `raul` (ADR-0004): with no arguments it opens the window, with any it runs the same
//! `raul_cli::run` as the command-line-only build.

#[cfg(test)]
use raul_testkit as _;

use std::process::ExitCode;

fn main() -> ExitCode {
    // Started by a window, this program ends when the window does, even when the window was killed (#989).
    raul_runner::exit_with_owner();
    let args: Vec<String> = std::env::args().skip(1).collect();
    // The game runs in a child of raul's own binary (ADR-0016); nothing else may run before it.
    if raul_engine::is_play_mode(&args) {
        return ExitCode::from(raul_engine::play_mode(&mut std::io::stderr()));
    }
    raul_gui::enable_play_mode();
    // The Doctor's capabilities file for an nv-rs Instance is written from the engine's own text (#398).
    if let Some(text) = raul_engine::capabilities() {
        raul_core::capabilities::provide(text);
    }
    // A parent that already read the Nexus key hands it over on standard input, so this process never opens the keyring.
    let args = match raul_cli::take_key_handoff(&args, &mut std::io::stdin().lock()) {
        Ok(args) => args,
        Err(why) => {
            eprintln!("{why}");
            return ExitCode::from(2);
        }
    };
    if let Some(code) = raul_cli::settle_update_at_start(&args, &mut std::io::stderr()) {
        return ExitCode::from(code);
    }
    if args.is_empty() {
        return raul_gui::open();
    }
    ExitCode::from(raul_cli::run(
        &args,
        &mut std::io::stdout(),
        &mut std::io::stderr(),
    ))
}
