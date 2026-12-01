// SPDX-License-Identifier: GPL-3.0-only
//! The numbers behind the benchmark history chart of the Benchmarks page, without any drawing: the scale of the frame rate axis,
//! the point the keyboard is on, and what a point says in words.

/// How many runs the chart draws at most; the older runs stay in the history and are reached by the fold under it.
pub const CHART_RUNS: usize = 12;

/// The frame rate axis: whole tens from `floor` to `ceil`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale {
    /// The lowest line.
    pub floor: f64,
    /// The highest line.
    pub ceil: f64,
}

impl Scale {
    /// The scale that holds `values` with six frames per second of room above and below (the demo's), `None` without any
    /// finite value.
    pub fn of(values: impl IntoIterator<Item = f64>) -> Option<Scale> {
        let (lo, hi) = values
            .into_iter()
            .filter(|v| v.is_finite())
            .fold((f64::MAX, f64::MIN), |(lo, hi), v| (lo.min(v), hi.max(v)));
        if lo > hi {
            return None;
        }
        let floor = (((lo - 6.0) / 10.0).floor() * 10.0).max(0.0);
        let ceil = (((hi + 6.0) / 10.0).ceil() * 10.0).max(floor + 10.0);
        Some(Scale { floor, ceil })
    }

    /// The value of every line of the axis, lowest first.
    pub fn ticks(&self) -> Vec<f64> {
        let mut ticks = Vec::new();
        let mut at = self.floor;
        while at <= self.ceil + 1e-9 {
            ticks.push(at);
            at += 10.0;
        }
        ticks
    }

    /// Where `value` sits between the floor (0) and the ceiling (1), clamped.
    #[allow(clippy::cast_possible_truncation)]
    pub fn fraction(&self, value: f64) -> f32 {
        (((value - self.floor) / (self.ceil - self.floor)).clamp(0.0, 1.0)) as f32
    }
}

/// The point after `current` (or before it when `forward` is false) among `len` points; the first point when the keyboard
/// was on none, and the ends stay where they are. `None` without points.
pub fn step_focus(current: Option<usize>, len: usize, forward: bool) -> Option<usize> {
    if len == 0 {
        return None;
    }
    Some(match (current, forward) {
        (None, true) => 0,
        (None, false) => len - 1,
        (Some(i), true) => (i + 1).min(len - 1),
        (Some(i), false) => i.saturating_sub(1).min(len - 1),
    })
}

/// What a point says: "73 fps average, 49 fps 1 % low, 27 Nov", with the change of setup before it when there was one.
pub fn point_text(average: f64, low: f64, date: &str, change: Option<&str>) -> String {
    let base = format!("{average:.0} fps average, {low:.0} fps 1 % low, {date}");
    match change {
        Some(change) => format!("{base}. Before it: {change}"),
        None => base,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scale_holds_the_values_in_whole_tens_with_room() {
        let s = Scale::of([68.0, 74.0, 44.0]).unwrap();
        assert_eq!((s.floor, s.ceil), (30.0, 80.0));
        assert_eq!(s.ticks(), [30.0, 40.0, 50.0, 60.0, 70.0, 80.0]);
        assert!((s.fraction(55.0) - 0.5).abs() < 1e-6);
        assert!(s.fraction(0.0).abs() < 1e-6 && (s.fraction(500.0) - 1.0).abs() < 1e-6);
        let flat = Scale::of([60.0]).unwrap();
        assert_eq!((flat.floor, flat.ceil), (50.0, 70.0));
        let low = Scale::of([2.0, 3.0]).unwrap();
        assert_eq!(low.floor, 0.0, "never below nothing");
        assert_eq!(Scale::of([]), None);
        assert_eq!(Scale::of([f64::NAN]), None);
    }

    #[test]
    fn the_keyboard_walks_the_points_and_stops_at_the_ends() {
        assert_eq!(step_focus(None, 0, true), None);
        assert_eq!(step_focus(None, 3, true), Some(0));
        assert_eq!(step_focus(None, 3, false), Some(2));
        assert_eq!(step_focus(Some(0), 3, true), Some(1));
        assert_eq!(step_focus(Some(2), 3, true), Some(2));
        assert_eq!(step_focus(Some(0), 3, false), Some(0));
        assert_eq!(step_focus(Some(9), 3, false), Some(2));
    }

    #[test]
    fn a_point_reads_as_a_sentence() {
        assert_eq!(
            point_text(73.4, 48.6, "27 Nov", None),
            "73 fps average, 49 fps 1 % low, 27 Nov"
        );
        assert!(point_text(1.0, 1.0, "1 Jan", Some("Added X")).ends_with("Before it: Added X"));
    }
}
