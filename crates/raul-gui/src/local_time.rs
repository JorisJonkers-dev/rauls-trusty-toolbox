// SPDX-License-Identifier: GPL-3.0-only
//! The local time zone, for the times the logs show: the offset comes from [`raul_ui_service::local_zone`], the time of
//! day from [`raul_ui_model::pages::mods_test::clock_at`].

use raul_ui_model::pages::mods_test::clock_at;

/// Seconds east of UTC the local zone is, asked once.
pub fn offset_secs() -> i32 {
    raul_ui_service::local_zone::offset_secs()
}

/// The local time of day of `unix_secs`, "21:28:32".
pub fn clock(unix_secs: u64) -> String {
    clock_at(unix_secs, offset_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_local_clock_is_the_utc_clock_moved_by_the_zone() {
        let at = 1_796_761_712;
        let moved = i64::from(offset_secs());
        let utc = clock_at(at, 0);
        let local = clock(at);
        let secs = |t: &str| -> i64 {
            let p: Vec<i64> = t.split(':').map(|n| n.parse().unwrap()).collect();
            p[0] * 3600 + p[1] * 60 + p[2]
        };
        assert_eq!((secs(&utc) + moved).rem_euclid(86_400), secs(&local));
    }
}
