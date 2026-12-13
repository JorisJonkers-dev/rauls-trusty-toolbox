// SPDX-License-Identifier: GPL-3.0-only
//! The component gallery: every component of `raul_gui::ui` by name, with the demo its own file draws, for a
//! person to look at: `cargo run --example ui_gallery`. The list is `raul_gui::ui::COMPONENTS`; nothing here
//! names a component. Nothing compares what it shows and CI does not run it.

use raul_testkit as _;

use eframe::egui;
use raul_gui::ui::{COMPONENTS, tokens};

/// The gallery window: the list of components and the one that is shown.
#[derive(Default)]
struct Gallery {
    /// The index of the shown component in the list.
    shown: usize,
    /// Whether every component is shown, one under the other.
    all: bool,
}

impl Gallery {
    fn list(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            if ui.selectable_label(self.all, "All components").clicked() {
                self.all = true;
            }
            for (index, component) in COMPONENTS.iter().enumerate() {
                let chosen = !self.all && self.shown == index;
                if ui.selectable_label(chosen, component.name).clicked() {
                    self.shown = index;
                    self.all = false;
                }
            }
        });
    }

    fn stage(&self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let shown = if self.all {
                    COMPONENTS
                } else {
                    &COMPONENTS[self.shown..=self.shown]
                };
                for component in shown {
                    ui.heading(component.name);
                    ui.add_space(tokens::GAP_M);
                    ui.push_id(component.module, |ui| (component.demo)(ui));
                    ui.add_space(tokens::PAD);
                }
            });
    }
}

impl eframe::App for Gallery {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::left("components")
            .resizable(false)
            .exact_size(200.0)
            .show(ui, |ui| self.list(ui));
        egui::CentralPanel::default_margins().show(ui, |ui| self.stage(ui));
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "Raul's Toolbox components",
        raul_gui::native_options(),
        Box::new(|cc| {
            raul_gui::set_up(&cc.egui_ctx);
            Ok(Box::new(Gallery::default()))
        }),
    )
}
