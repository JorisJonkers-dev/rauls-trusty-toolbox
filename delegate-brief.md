# Delegate brief: rauls-trusty-toolbox GUI repair

You fix one chunk: the issue ids, files and focus the orchestrator gave you. Nothing else.

## Where and how
- Work only inside your worktree. Edit only your chunk's files, their `#[cfg(test)]` modules and the
  tests they own. If the fix needs another file, stop and report which one and why.
- Every cargo command goes through `~/.local/share/raul-gallery/raul-cargo <args>`, run from inside
  the worktree. Never call cargo directly.
- The gate, in order: `raul-cargo fmt --all -- --check`, `raul-cargo clippy --workspace --all-targets
  -- -D warnings`, then the tests of raul-gui, raul-ui-model and raul-ui-service. All must pass.
- Never use pkill or killall. Stop only processes you started, by their pid.
- Never touch `components/` submodules or commit on a detached submodule HEAD.

## Repository rules
- docs/design/demo-vue (the Vue demo) is the golden standard. When visible behaviour changes (a label, button, state or
  hover), change the demo first, then the app, using the same words.
- Words follow GLOSSARY.md (Instance, Profile, Mod, LOD). Reuse existing label consts.
- New source files start with `// SPDX-License-Identifier: GPL-3.0-only`.
- Fixtures are synthetic only: no game data, mod archives or Windows binaries.
- Verify values, not commands: assert what the user sees and the exact arguments sent.
- Do not restructure (docs/PLAN.md governs structure). Add no new dependencies.

## Tests
- Every issue you fix gets a test that fails without your fix. Drive the real page with the
  egui_kittest `Harness` through the page's existing `harness(...)` helper and `Recording` executor.
- Find widgets by what the user reads: `query_by_label`, `get_by_label`, `query_all_by_label`.
  Check roles with `accesskit_node().role()`.
- When a test exercises a covered widget, call `covers(&[ids::...])`.
- Test behaviour over pixels: never compare screenshots or snapshots. A layout check compares node
  bounds (inside, not overlapping) at the window width the issue names.
- Wait with `wait_for_call` or `wait_for_label`, never with sleeps or fixed frame counts.
- Never delete, `#[ignore]`, loosen or rewrite an existing test or assertion. If an old test fails,
  the code is wrong. If you believe the test is wrong, stop and report it, quoting the demo.

## Exemplar (crates/raul-gui/src/pages/versions.rs)
    #[test]
    fn the_update_button_sits_beside_the_version_and_checks_for_updates() {
        covers(&[ids::gui::pages::UPDATE_BUTTON]);
        let exec = Arc::new(Recording::default());
        let mut h = harness("active", exec.clone());
        h.run();
        assert_eq!(exec.count("update check"), 0, "nothing checks before a click");
        assert!(h.query_by_label("0.5.0").is_some(), "the Toolbox's own version is shown");
        let button = h.get_by_label(CHECK_AGAIN);
        assert_eq!(button.accesskit_node().role(),
            eframe::egui::accesskit::Role::Button, "the check is a real button");
        button.click();
        let call = wait_for_call(&mut h, &exec, "update check");
        assert_eq!(call, ["update", "check", "--json"], "the button checks");
        wait_for_label(&mut h, UPDATE_ALL);
    }

## When done, report
- For each issue id: fixed, partial or blocked, with the test name.
- The files you changed. Any file you needed but did not own.
- The gate output's final lines.