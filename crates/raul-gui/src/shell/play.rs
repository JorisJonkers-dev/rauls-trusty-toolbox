// SPDX-License-Identifier: GPL-3.0-only
//! The Play button of the top bar as plain data (the demo's `playButton` in `shell.ts`): its words, look and what a
//! press does, from the one rule of [`crate::play_state`]. Nothing here draws or starts anything.

use crate::catalogue as msg;
use crate::play_state::PlayState;
use crate::ui::button::Kind;
use crate::ui::types::IconName;
use raul_ui_model::pages::PageId;

crate::texts!(TEXTS {
    PLAY_TITLE = "Checks this profile, then starts the game";
});

/// What a press on the button asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayPress {
    /// Start the game.
    Play,
    /// Stop the game.
    Stop,
    /// Open the page of the job that holds the game.
    Show(PageId),
}

/// The button the top bar shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayButton {
    /// Its words.
    pub label: String,
    /// Primary, or secondary while the game runs or a job holds it.
    pub kind: Kind,
    /// Its icon.
    pub icon: IconName,
    /// The spinner in place of the icon.
    pub busy: bool,
    /// It cannot be pressed.
    pub dis: bool,
    /// What the pointer reads over it.
    pub title: Option<String>,
    /// What a press asks for; `None` when it cannot be pressed.
    pub press: Option<PlayPress>,
}

/// The button for `state`. `played_secs` is how long the game runs, for Stop's words.
pub fn play_button(state: &PlayState, played_secs: u64) -> PlayButton {
    let play = |label: &str| PlayButton {
        label: label.to_owned(),
        kind: Kind::Primary,
        icon: IconName::Play,
        busy: false,
        dis: false,
        title: None,
        press: None,
    };
    match state {
        PlayState::Playing => PlayButton {
            kind: Kind::Sec,
            icon: IconName::Stop,
            press: Some(PlayPress::Stop),
            ..play(&format!(
                "{} · {}",
                msg::STOP,
                raul_core::playtime::duration_text(played_secs)
            ))
        },
        // A job holds the game, which the demo has no state for: the button names the job and goes to its page.
        PlayState::Held(job) => PlayButton {
            kind: Kind::Sec,
            icon: IconName::Stop,
            title: Some(msg::PLAY_HELD_HOVER.to_owned()),
            press: Some(PlayPress::Show(job.page())),
            ..play(&format!("{} ({})", job.label(), msg::GO_TO))
        },
        PlayState::Starting => PlayButton {
            busy: true,
            dis: true,
            title: Some(crate::pages::home::LINE_STARTING.to_owned()),
            ..play(crate::pages::home::PLAY_STARTING)
        },
        PlayState::Blocked(why) => PlayButton {
            dis: true,
            title: Some(format!("{} {}", why.what, why.detail)),
            ..play(msg::PLAY)
        },
        PlayState::Ready => PlayButton {
            title: Some(PLAY_TITLE.to_owned()),
            press: Some(PlayPress::Play),
            ..play(msg::PLAY)
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play_state::GameJob;

    #[test]
    fn ready_is_the_primary_play_that_starts_the_game_and_says_how() {
        let b = play_button(&PlayState::Ready, 0);
        assert_eq!(
            (b.label.as_str(), b.kind, b.icon),
            (msg::PLAY, Kind::Primary, IconName::Play)
        );
        assert_eq!(b.press, Some(PlayPress::Play));
        assert_eq!(b.title.as_deref(), Some(PLAY_TITLE));
        assert!(!b.dis && !b.busy);
    }

    #[test]
    fn a_running_game_is_a_secondary_stop_with_the_time_played() {
        let b = play_button(&PlayState::Playing, 125);
        assert!(b.label.starts_with("Stop · "), "{}", b.label);
        assert_eq!((b.kind, b.icon), (Kind::Sec, IconName::Stop));
        assert_eq!(b.press, Some(PlayPress::Stop));
    }

    #[test]
    fn a_job_that_holds_the_game_names_it_and_goes_to_its_page() {
        let b = play_button(&PlayState::Held(GameJob::Stability), 0);
        assert_eq!(b.label, "Stability test running (Go to)");
        assert_eq!(b.press, Some(PlayPress::Show(PageId::Stability)));
        assert_eq!(b.title.as_deref(), Some(msg::PLAY_HELD_HOVER));
    }

    #[test]
    fn starting_turns_and_blocked_says_why_and_neither_can_be_pressed() {
        let b = play_button(&PlayState::Starting, 0);
        assert!(b.busy && b.dis && b.press.is_none());
        let b = play_button(&PlayState::Blocked(msg::PLAY_NO_GAME), 0);
        assert!(!b.busy && b.dis && b.press.is_none());
        assert!(
            b.title
                .as_deref()
                .is_some_and(|t| t.starts_with(msg::PLAY_NO_GAME.what))
        );
    }
}
