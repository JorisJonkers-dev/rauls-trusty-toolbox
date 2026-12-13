// SPDX-License-Identifier: GPL-3.0-only
//! The Collections page of the Mods group (demo: "Collections", screenshots 97-99, 173, 182-183): the collections the
//! Toolbox carries, one of them opened to see what the Profile has of it and what is still to download, and the
//! install of what is downloaded. The page is its own sidebar entry; the work is the Mod lists of [`super::mod_lists`],
//! which read and install through the `raul modlist` commands.

use super::mod_lists::{self, ModLists};
use super::{Page, PageCx};
use crate::catalogue::PAGE_COLLECTIONS;
use eframe::egui;
use raul_ui_model::pages::{PageId, View};

/// The page.
#[derive(Debug, Default)]
pub struct Collections {
    lists: ModLists,
}

impl Collections {
    /// The page in `state`, as a fixture shows it; it reads nothing by itself.
    pub fn with(state: mod_lists::State) -> Collections {
        Collections {
            lists: ModLists::with(state),
        }
    }
}

impl Page for Collections {
    fn view(&self) -> View {
        View::Page(PageId::Collections)
    }

    fn title(&self) -> &'static str {
        PAGE_COLLECTIONS
    }

    fn state_line(&self) -> String {
        let n = self.lists.collection_count();
        if n == 1 {
            "1 collection".to_owned()
        } else {
            format!("{n} collections")
        }
    }

    fn tools(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        self.lists.tools(ui, cx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut PageCx<'_>) {
        self.lists.ui(ui, cx);
    }

    fn texts(&self) -> &'static [(&'static str, &'static str)] {
        mod_lists::TEXTS
    }
}

/// The states of the page the pictures and the layout test draw.
pub fn fixtures() -> Vec<super::Fixture> {
    mod_lists::states()
        .into_iter()
        .map(|(name, state)| super::Fixture::new(name, Collections::with(state)))
        .collect()
}
