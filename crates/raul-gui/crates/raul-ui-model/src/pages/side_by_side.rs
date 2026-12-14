// SPDX-License-Identifier: GPL-3.0-only
//! The toolkit-free state of the Side by side page of the Mods group (demo: "Side by side", US-TESTS-07 to 09): which
//! place is shown, side by side or single, the two pictures compared (a profile and one of its
//! versions each, by id). The zoom and pan of the pictures are the shared picture component's own.

/// How the two sets show.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Compare {
    /// Set A and set B next to each other.
    #[default]
    SideBySide,
    /// Only set B, the one chosen last (the newest by default).
    Single,
}

impl Compare {
    /// Both, in the order the control shows them.
    pub const ALL: [Compare; 2] = [Compare::SideBySide, Compare::Single];

    /// Its label.
    pub fn label(self) -> &'static str {
        match self {
            Compare::SideBySide => "Side by side",
            Compare::Single => "Single",
        }
    }
}

/// The state of the card.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct State {
    /// The place shown; `None` until the card has a list of places to choose from.
    pub place: Option<String>,
    /// All the places are shown, wrapped, instead of one strip to scroll.
    pub show_all: bool,
    /// Side by side or single.
    pub compare: Compare,
    /// The set on the left (A), by id.
    pub a: Option<String>,
    /// The set on the right (B), by id.
    pub b: Option<String>,
}

impl State {
    /// Puts the card in order for the places and sets there are now: the place shown is one of the places (the first one
    /// when it is not), B is a set (the newest when it is not) and A another one (the one before B when it is not).
    pub fn settle(&mut self, places: &[String], sets: &[String]) {
        self.settle_place(places);
        self.settle_sets(sets);
    }

    /// The place shown is one of `places`: the first one when it is not.
    pub fn settle_place(&mut self, places: &[String]) {
        if self.place.as_ref().is_none_or(|p| !places.contains(p)) {
            self.place = places.first().cloned();
        }
    }

    /// B is one of `sets` (the newest when it is not) and A another one (the one before B when it is not).
    pub fn settle_sets(&mut self, sets: &[String]) {
        if self.b.as_ref().is_none_or(|b| !sets.contains(b)) {
            self.b = sets.last().cloned();
        }
        if self.a.as_ref().is_none_or(|a| !sets.contains(a)) {
            self.a = sets
                .iter()
                .rev()
                .find(|s| Some(*s) != self.b.as_ref())
                .cloned();
        }
    }

    /// Chooses `place`.
    pub fn choose_place(&mut self, place: &str) {
        self.place = Some(place.to_owned());
    }

    /// The place after (or before) the one shown; stays at the ends.
    pub fn step_place(&mut self, places: &[String], forward: bool) {
        let at = self
            .place
            .as_ref()
            .and_then(|p| places.iter().position(|s| s == p));
        let next = match (at, forward) {
            (None, _) => places.first(),
            (Some(i), true) => places.get(i + 1).or(places.get(i)),
            (Some(i), false) => places.get(i.saturating_sub(1)),
        };
        if let Some(next) = next.cloned() {
            self.choose_place(&next);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(n: &[&str]) -> Vec<String> {
        n.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn the_card_settles_on_the_first_place_the_newest_set_and_the_one_before_it() {
        let mut s = State::default();
        s.settle(&names(&["a", "b"]), &names(&["s1", "s2", "s3"]));
        assert_eq!(s.place.as_deref(), Some("a"));
        assert_eq!((s.b.as_deref(), s.a.as_deref()), (Some("s3"), Some("s2")));
        // A choice that is still there stays; one that is gone is replaced.
        s.a = Some("s1".into());
        s.place = Some("b".into());
        s.settle(&names(&["a", "b"]), &names(&["s1", "s2", "s3"]));
        assert_eq!(
            (s.a.as_deref(), s.place.as_deref()),
            (Some("s1"), Some("b"))
        );
        s.settle(&names(&["z"]), &names(&["s9"]));
        assert_eq!(s.place.as_deref(), Some("z"));
        assert_eq!((s.b.as_deref(), s.a.as_deref()), (Some("s9"), None));
        s.settle(&[], &[]);
        assert_eq!((s.place, s.a, s.b), (None, None, None));
    }

    #[test]
    fn stepping_through_the_places_follows_the_search_and_stops_at_the_ends() {
        let places = names(&["a1", "b", "a2"]);
        let mut s = State::default();
        s.step_place(&places, true);
        assert_eq!(s.place.as_deref(), Some("a1"), "from none, the first");
        s.step_place(&places, true);
        assert_eq!(s.place.as_deref(), Some("b"));
        s.step_place(&places, false);
        s.step_place(&places, false);
        assert_eq!(s.place.as_deref(), Some("a1"));
        s.step_place(&places, true);
        s.step_place(&places, true);
        assert_eq!(s.place.as_deref(), Some("a2"));
        s.step_place(&places, true);
        assert_eq!(s.place.as_deref(), Some("a2"), "stays at the end");
        s.step_place(&[], true);
        assert_eq!(s.place.as_deref(), Some("a2"), "nothing to step to");
    }

    #[test]
    fn choosing_a_place_sets_it() {
        let mut s = State::default();
        s.choose_place("novac");
        assert_eq!(s.place.as_deref(), Some("novac"));
    }

    #[test]
    fn the_two_ways_to_compare_have_names() {
        let labels: Vec<_> = Compare::ALL.iter().map(|c| c.label()).collect();
        assert_eq!(labels, ["Side by side", "Single"]);
    }
}
