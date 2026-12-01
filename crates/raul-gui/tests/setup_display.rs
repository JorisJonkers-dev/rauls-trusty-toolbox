// SPDX-License-Identifier: GPL-3.0-only
//! The wizard in the display settings the app has: high contrast and larger text.

use raul_testkit as _;

use raul_gui::pages;

mod common;

/// Every wizard state in high contrast and in larger text, at the smallest window and a usual one: nothing reaches
/// past the right edge, and every button keeps its name. (Both settings exist in the app: Settings, Appearance.)
#[test]
fn every_wizard_state_fits_and_names_its_buttons_in_high_contrast_and_larger_text() {
    use egui_kittest::Harness;
    use egui_kittest::kittest::{By, NodeT, Queryable};
    use raul_gui::jobs::Jobs;
    use raul_gui::shell::App;
    use raul_ui_service::{Exec, Output};
    use std::sync::Arc;

    struct Quiet;
    impl Exec for Quiet {
        fn run(&self, _: &[String]) -> Result<Output, String> {
            Ok(Output {
                code: Some(0),
                stdout: "{}".into(),
                stderr: String::new(),
            })
        }
    }
    let mut problems = Vec::new();
    for (high_contrast, larger_text) in [(true, false), (false, true), (true, true)] {
        for size in [[402.0_f32, 480.0], [1280.0, 800.0]] {
            for fixture in pages::fixtures() {
                if fixture.page.view().slug() != "setup" {
                    continue;
                }
                let name = fixture.name;
                let app = App::fixture(
                    fixture,
                    Jobs::new(Arc::new(Quiet))
                        .scripted(&["config-list", "config-get"])
                        .with_nexus(common::no_nexus()),
                );
                let mut h = Harness::builder().with_size(size).build_eframe(|cc| {
                    raul_gui::set_up(&cc.egui_ctx);
                    app
                });
                let mut display = raul_gui::theme::display(&h.ctx);
                display.high_contrast = high_contrast;
                display.larger_text = larger_text;
                raul_gui::theme::apply(&h.ctx, display);
                h.run_steps(4);
                for node in h.root().query_all(By::new()) {
                    let n = node.accesskit_node();
                    if n.role() == eframe::egui::accesskit::Role::Button
                        && n.label().is_none_or(|l| l.trim().is_empty())
                    {
                        problems.push(format!("{name}: a button without a name"));
                    }
                    let in_field = n
                        .parent()
                        .is_some_and(|p| p.role() == eframe::egui::accesskit::Role::TextInput);
                    if let Some(r) = n.bounding_box()
                        && !in_field
                        && r.x1 > f64::from(size[0]) + 1.0
                    {
                        problems.push(format!(
                            "{name} (contrast {high_contrast}, large {larger_text}, {size:?}): {:?} reaches x {:.0}",
                            n.label().or(n.value()),
                            r.x1
                        ));
                    }
                }
            }
        }
    }
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
