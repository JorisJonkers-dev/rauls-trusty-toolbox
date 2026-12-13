// SPDX-License-Identifier: GPL-3.0-only
//! The gallery, for a person to look at next to the design demo: `cargo run --example ui_gallery`. Two sections:
//! "Components", every component of `raul_gui::ui` by name with the demo its own file draws (the list is
//! `raul_gui::ui::COMPONENTS`; nothing here names a component), and "Shell and pages", the window's frame around
//! each page fixture in its states (`shell.rs`). It needs no Instance and no game. Nothing compares what it shows,
//! CI does not run it, and it is an example: the app does not ship it.

use raul_testkit as _;

mod shell;

use eframe::egui;
use raul_gui::ui::{COMPONENTS, tokens};

/// What the stage shows.
#[derive(PartialEq, Eq, Clone, Copy)]
enum Shown {
    /// A component by its index in the list.
    Component(usize),
    /// Every component, one under the other.
    AllComponents,
    /// An entry of the shell section, by its index.
    Shell(usize),
}

/// The gallery window: the two lists and what is shown.
struct Gallery {
    shown: Shown,
    /// The shell section's entries.
    entries: Vec<shell::Entry>,
    /// The shell of the shown shell entry, made when it is chosen.
    app: Option<raul_gui::shell::App>,
}

impl Gallery {
    fn new() -> Gallery {
        Gallery {
            shown: Shown::Component(0),
            entries: shell::entries(),
            app: None,
        }
    }

    fn choose(&mut self, shown: Shown) {
        if self.shown != shown {
            self.app = match shown {
                Shown::Shell(index) => Some(shell::app(&self.entries[index])),
                _ => None,
            };
            self.shown = shown;
        }
    }

    fn list(&mut self, ui: &mut egui::Ui) {
        egui::ScrollArea::vertical().show(ui, |ui| {
            ui.strong("Components");
            let mut chosen = None;
            if ui
                .selectable_label(self.shown == Shown::AllComponents, "All components")
                .clicked()
            {
                chosen = Some(Shown::AllComponents);
            }
            for (index, component) in COMPONENTS.iter().enumerate() {
                let on = self.shown == Shown::Component(index);
                if ui.selectable_label(on, component.name).clicked() {
                    chosen = Some(Shown::Component(index));
                }
            }
            ui.add_space(tokens::PAD);
            ui.strong("Shell and pages");
            for (index, entry) in self.entries.iter().enumerate() {
                if ui
                    .selectable_label(self.shown == Shown::Shell(index), &entry.label)
                    .clicked()
                {
                    chosen = Some(Shown::Shell(index));
                }
            }
            if let Some(shown) = chosen {
                self.choose(shown);
            }
        });
    }

    fn stage(&mut self, ui: &mut egui::Ui) {
        if let (Shown::Shell(index), Some(app)) = (self.shown, self.app.as_mut()) {
            let entry = &self.entries[index];
            ui.heading(format!(
                "{}, {} by {}",
                entry.label, entry.size[0], entry.size[1]
            ));
            ui.add_space(tokens::GAP_M);
            egui::ScrollArea::both()
                .auto_shrink([false, false])
                .show(ui, |ui| shell::draw(ui, app, entry.size));
            return;
        }
        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let shown = match self.shown {
                    Shown::AllComponents => COMPONENTS,
                    Shown::Component(index) => &COMPONENTS[index..=index],
                    Shown::Shell(_) => &[],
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
            .exact_size(220.0)
            .show(ui, |ui| self.list(ui));
        egui::CentralPanel::default_margins().show(ui, |ui| self.stage(ui));
    }
}

fn main() -> eframe::Result {
    eframe::run_native(
        "Raul's Toolbox gallery",
        raul_gui::native_options(),
        Box::new(|cc| {
            raul_gui::set_up(&cc.egui_ctx);
            Ok(Box::new(Gallery::new()))
        }),
    )
}
