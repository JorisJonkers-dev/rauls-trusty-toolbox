// SPDX-License-Identifier: GPL-3.0-only
//! Back and Forward of the top bar (the demo's `HIST` in `pages.js`): the views shown before and after the one on show.
//! Every view the window moves to is followed once a frame; Back and Forward move through what was followed and are
//! not followed themselves. At most [`LIMIT`] views are kept behind.

use raul_ui_model::pages::View;

/// How many views Back can return through (the demo keeps 50).
pub const LIMIT: usize = 50;

/// The views behind and ahead of the one on show.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct History {
    back: Vec<View>,
    fwd: Vec<View>,
    cur: Option<View>,
}

impl History {
    /// Takes note of the view on show: a view other than the last one noted goes on top of the views behind, and the
    /// views ahead are forgotten.
    pub fn follow(&mut self, view: View) {
        match self.cur {
            Some(cur) if cur == view => {}
            Some(cur) => {
                self.back.push(cur);
                if self.back.len() > LIMIT {
                    self.back.remove(0);
                }
                self.fwd.clear();
                self.cur = Some(view);
            }
            None => self.cur = Some(view),
        }
    }

    /// Whether there is a view to go back to.
    pub fn can_back(&self) -> bool {
        !self.back.is_empty()
    }

    /// Whether there is a view to go forward to.
    pub fn can_fwd(&self) -> bool {
        !self.fwd.is_empty()
    }

    /// The view before the one on show, which is now ahead; `None` when there is none.
    pub fn back(&mut self) -> Option<View> {
        let to = self.back.pop()?;
        if let Some(cur) = self.cur.replace(to) {
            self.fwd.push(cur);
        }
        Some(to)
    }

    /// The view after the one on show, which is now behind; `None` when there is none.
    pub fn forward(&mut self) -> Option<View> {
        let to = self.fwd.pop()?;
        if let Some(cur) = self.cur.replace(to) {
            self.back.push(cur);
        }
        Some(to)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use raul_ui_model::pages::PageId;

    fn page(p: PageId) -> View {
        View::Page(p)
    }

    #[test]
    fn the_first_view_has_nowhere_to_go_back_or_forward_to() {
        let mut h = History::default();
        h.follow(page(PageId::Home));
        h.follow(page(PageId::Home));
        assert!(!h.can_back() && !h.can_fwd());
        assert_eq!(h.back(), None);
        assert_eq!(h.forward(), None);
    }

    #[test]
    fn back_returns_to_the_view_before_and_forward_comes_back() {
        let mut h = History::default();
        for p in [PageId::Home, PageId::Mods, PageId::Lod] {
            h.follow(page(p));
        }
        assert_eq!(h.back(), Some(page(PageId::Mods)));
        // The frame after Back follows the view it went to: that is no new step.
        h.follow(page(PageId::Mods));
        assert_eq!(h.back(), Some(page(PageId::Home)));
        assert!(!h.can_back() && h.can_fwd());
        assert_eq!(h.forward(), Some(page(PageId::Mods)));
        assert_eq!(h.forward(), Some(page(PageId::Lod)));
        assert!(!h.can_fwd());
    }

    #[test]
    fn a_new_view_after_back_forgets_the_views_ahead() {
        let mut h = History::default();
        for p in [PageId::Home, PageId::Mods] {
            h.follow(page(p));
        }
        h.back();
        h.follow(page(PageId::Doctor));
        assert!(!h.can_fwd());
        assert_eq!(h.back(), Some(page(PageId::Home)));
    }

    #[test]
    fn only_the_last_fifty_views_are_kept_behind() {
        let mut h = History::default();
        for i in 0..=LIMIT + 5 {
            h.follow(page(if i % 2 == 0 {
                PageId::Home
            } else {
                PageId::Mods
            }));
        }
        let mut steps = 0;
        while h.back().is_some() {
            steps += 1;
        }
        assert_eq!(steps, LIMIT);
    }
}
