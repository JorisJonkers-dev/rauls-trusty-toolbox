// SPDX-License-Identifier: GPL-3.0-only
//! The system-test kit: everything a system test needs that is not the code under test.
//!
//! * [`isolate`] runs one test body in a child process whose `HOME`, XDG and Toolbox folders are a sandbox made for
//!   that test, and checks that the person's real Toolbox folders were not touched. Nothing in this crate reads or
//!   writes the real folders, and nothing opens the OS keyring (`RAUL_NO_KEYRING=1` is set in the child).
//! * [`world`] writes a synthetic New Vegas copy (executable stub, valid plugins with masters, a BSA, a base
//!   `Data` folder), an optional Fallout 3 copy, a TTW `.mpi` package, mod archives and a LOOT masterlist, all into
//!   a folder the test names. Every file is generated in code at test time; no game data or archive is committed.
//!
//! Usage from a test in `crates/raul-gui/tests`:
//!
//! ```ignore
//! #[test]
//! fn my_journey() {
//!     raul_systest::isolate::run("my_journey", |sandbox| {
//!         let world = raul_systest::world::World::new(sandbox.work()).with_fallout3();
//!         // drive the code under test with world.game(), world.storage(), ...
//!     });
//! }
//! ```
//!
//! The key passed to [`isolate::run`] must be a substring of the test's name, because the child process runs the
//! test binary filtered to that name.

#[cfg(test)]
use raul_testkit as _;

pub mod isolate;
pub mod world;
