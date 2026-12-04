// SPDX-License-Identifier: GPL-3.0-only
//! The install the setup Mods step runs for a Mod list: the Mods the list names, put in order into the profile.
//!
//! It is `raul modlist fill`: the files the list wants and the Profile lacks are fetched first (a Premium account
//! downloads them, a Free account is given the page of each file), then the list is installed in order. The
//! Profile is always named, so a run never lands in whichever profile the Instance happens to hold.

use raul_ui_model::pages::settings::Command;

/// The command that fetches what `profile` of `instance` lacks of `list`, then installs the list into it.
pub fn install_missing(list: &str, instance: &str, profile: &str) -> Command {
    Command::write(
        "modlist-fill",
        2,
        &[
            "modlist",
            "fill",
            list,
            "--instance",
            instance,
            "--profile",
            profile,
        ],
    )
}

/// The command that fetches what `profile` of `instance` lacks of `list` and stops there: the files are kept in the
/// downloads folder, ready to install, and nothing is put into the Instance.
pub fn download_missing(list: &str, instance: &str, profile: &str) -> Command {
    Command::write(
        "modlist-fill",
        2,
        &[
            "modlist",
            "fill",
            list,
            "--instance",
            instance,
            "--profile",
            profile,
            "--no-install",
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_download_fills_the_named_profile_and_stops_before_the_install() {
        let c = download_missing("tiny", "/inst", "Default");
        assert_eq!(c.id, "modlist-fill");
        assert!(c.writes);
        assert_eq!(c.words.last().map(String::as_str), Some("--no-install"));
        assert!(c.shown().contains("--no-install"));
    }

    #[test]
    fn the_install_fills_the_named_profile_and_writes() {
        let c = install_missing("tiny", "/inst", "Default");
        assert_eq!(c.id, "modlist-fill");
        assert!(c.writes);
        assert_eq!(c.head, 2);
        assert_eq!(
            c.words,
            [
                "modlist",
                "fill",
                "tiny",
                "--instance",
                "/inst",
                "--profile",
                "Default"
            ]
        );
    }
}
