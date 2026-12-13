// SPDX-License-Identifier: GPL-3.0-only
//! What the sidebar shows (the demo's `navGroups` in `shell.ts`): the pages in their three groups, the open one marked,
//! a spinner where a job runs and the attention dot where a page needs it. Plain data for [`crate::ui::sidebar`];
//! nothing here draws.

use crate::catalogue as msg;
use crate::icons::Icon;
use crate::pages::NavFacts;
use crate::ui::types::{IconName, NavDot, NavGroup, NavItem, Sev};
use raul_ui_model::pages::{Attention, Flow, Group, PageId, Severity, View};

crate::texts!(TEXTS {
    ONE_WARNING = "1 warning";
    WARNINGS = "{n} warnings";
    ONE_PROBLEM = "1 problem";
    PROBLEMS = "{n} problems";
    WHY_UPDATE = "An update is available";
    WHY_UNSAVED = "You have unsaved changes";
    WHY_UNTESTED = "This version is not tested yet";
});

/// The title of a sidebar page.
pub fn page_title(page: PageId) -> &'static str {
    match page {
        PageId::Home => msg::PAGE_HOME,
        PageId::Benchmarks => msg::PAGE_BENCHMARKS,
        PageId::Stability => msg::PAGE_STABILITY,
        PageId::GameSettings => msg::PAGE_GAME_SETTINGS,
        PageId::Mods => msg::PAGE_MODS,
        PageId::Collections => msg::PAGE_COLLECTIONS,
        PageId::LoadOrder => msg::PAGE_LOAD_ORDER,
        PageId::Lod => msg::PAGE_LOD,
        PageId::SideBySide => msg::PAGE_SIDE_BY_SIDE,
        PageId::Versions => msg::PAGE_VERSIONS,
        PageId::ProfileVersions => msg::PAGE_PROFILE_VERSIONS,
        PageId::Doctor => msg::PAGE_DOCTOR,
        PageId::Settings => msg::PAGE_SETTINGS,
    }
}

/// The heading of a group, written in capitals as the demo's sidebar shows it.
fn group_head(group: Group) -> String {
    match group {
        Group::Play => msg::GROUP_PLAY,
        Group::Mods => msg::GROUP_MODS,
        Group::System => msg::GROUP_SYSTEM,
    }
    .to_uppercase()
}

/// The icon of a page in its page header, which the old page headers still draw.
pub(crate) fn page_icon(page: PageId) -> Icon {
    match page {
        PageId::Home => Icon::Home,
        PageId::Benchmarks => Icon::Bolt,
        PageId::Stability => Icon::Shield,
        PageId::GameSettings => Icon::Sliders,
        PageId::Mods => Icon::Mods,
        PageId::Collections => Icon::Archive,
        PageId::LoadOrder => Icon::Load,
        PageId::Lod => Icon::Lod,
        PageId::SideBySide => Icon::Camera,
        PageId::Versions => Icon::Versions,
        PageId::ProfileVersions => Icon::Clock,
        PageId::Doctor => Icon::Doctor,
        PageId::Settings => Icon::Settings,
    }
}

/// The page's icon, painted in `rect`: the old page headers draw it in their tile.
pub(crate) fn nav_icon(
    p: &eframe::egui::Painter,
    rect: eframe::egui::Rect,
    page: PageId,
    colour: eframe::egui::Color32,
) {
    crate::icons::paint(p, rect, page_icon(page), colour);
}

/// The icon of a page in the sidebar: the demo's `NAV`, where Collections is the box.
fn side_icon(page: PageId) -> IconName {
    match page {
        PageId::Collections => IconName::Box,
        other => page_icon(other),
    }
}

/// The id a sidebar item carries for `page`, which [`page_of`] reads back.
pub fn nav_id(page: PageId) -> &'static str {
    page.slug()
}

/// The page whose sidebar item carries `id`.
pub fn page_of(id: &str) -> Option<PageId> {
    PageId::ALL.into_iter().find(|p| nav_id(*p) == id)
}

/// The sidebar page a view belongs to: a flow is marked on the page it was opened from (the demo's `far` for `farset`,
/// `mods` for `ttw`); Setup belongs to none.
fn page_of_view(view: View) -> Option<PageId> {
    match view {
        View::Page(page) => Some(page),
        View::Flow(Flow::Ttw) => Some(PageId::Mods),
        View::Flow(Flow::LodSettings) => Some(PageId::Lod),
        View::Flow(Flow::Setup) => None,
    }
}

/// The words of a dot: how many and how bad (the demo's `ndot`), then why when the shell knows.
fn dot(sev: Sev, count: usize, why: Option<&str>) -> NavDot {
    let how_many = match (sev, count) {
        (Sev::Warn, 1) => ONE_WARNING.to_owned(),
        (Sev::Warn, n) => WARNINGS.replace("{n}", &n.to_string()),
        (Sev::Err, 1) => ONE_PROBLEM.to_owned(),
        (Sev::Err, n) => PROBLEMS.replace("{n}", &n.to_string()),
    };
    NavDot {
        sev,
        why: why.map_or_else(|| how_many.clone(), |w| format!("{how_many}: {w}")),
    }
}

/// The attention dot of a sidebar page, from what the app really knows and nothing else (the demo's `NOTES`).
///
/// * Home: none.
/// * System: a warning once the update check found a newer release.
/// * Versions: a warning while the Profile holds changes that are not saved as a version.
/// * Load order: what the page reports (missing masters, out of order, an untested change); until the page has read,
///   the load order errors that Home read.
/// * Stability tests: what the page reports; until then a warning while a setup with mods on is not tested.
/// * Every other page: what the page reports as needing attention. A count of zero shows nothing, and so does
///   information: the demo's dots are warnings and problems only.
pub fn nav_dot(page: PageId, attention: Option<&Attention>, facts: &NavFacts) -> Option<NavDot> {
    let reported = attention.filter(|a| a.count > 0).and_then(|a| {
        let sev = match a.severity {
            Severity::Warning => Sev::Warn,
            Severity::Problem => Sev::Err,
            Severity::Info => return None,
        };
        Some(dot(
            sev,
            usize::try_from(a.count).unwrap_or(usize::MAX),
            None,
        ))
    });
    match page {
        PageId::Home => None,
        PageId::Versions => facts
            .update_available
            .then(|| dot(Sev::Warn, 1, Some(WHY_UPDATE))),
        PageId::ProfileVersions => {
            (facts.unsaved_changes > 0).then(|| dot(Sev::Warn, 1, Some(WHY_UNSAVED)))
        }
        PageId::LoadOrder => reported.or_else(|| {
            facts
                .order_errors
                .filter(|n| *n > 0)
                .map(|n| dot(Sev::Warn, n, None))
        }),
        PageId::Stability => reported.or_else(|| {
            // An untested setup (a failed run records no pass, so it stays untested) wears a warning until a
            // passing run matches the setup.
            (facts.enabled_mods.is_some_and(|n| n > 0) && facts.known_stable == Some(false))
                .then(|| dot(Sev::Warn, 1, Some(WHY_UNTESTED)))
        }),
        _ => reported,
    }
}

/// The sidebar's groups for the window showing `view`: `dot_of` gives each page's dot and `busy` lists the pages that
/// run a long job.
pub fn nav_groups(
    view: View,
    dot_of: impl Fn(PageId) -> Option<NavDot>,
    busy: &[PageId],
) -> Vec<NavGroup> {
    let open = page_of_view(view);
    [Group::Play, Group::Mods, Group::System]
        .into_iter()
        .map(|group| NavGroup {
            head: group_head(group),
            items: PageId::ALL
                .into_iter()
                .filter(|p| p.group() == group)
                .map(|page| NavItem {
                    id: nav_id(page).to_owned(),
                    label: page_title(page).to_owned(),
                    icon: side_icon(page),
                    on: open == Some(page),
                    busy: busy.contains(&page),
                    dot: dot_of(page),
                })
                .collect(),
        })
        .collect()
}

/// The id of the sidebar item of the page on show: the item `aria-current` names. A flow names none.
pub fn current_id(view: View) -> &'static str {
    match view {
        View::Page(page) => nav_id(page),
        View::Flow(_) => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn warn(count: u32) -> Attention {
        Attention {
            severity: Severity::Warning,
            count,
        }
    }

    #[test]
    fn the_versions_dot_is_one_warning_while_changes_are_not_saved() {
        let with = NavFacts {
            unsaved_changes: 3,
            ..NavFacts::default()
        };
        assert_eq!(
            nav_dot(PageId::ProfileVersions, None, &with),
            Some(NavDot {
                sev: Sev::Warn,
                why: "1 warning: You have unsaved changes".to_owned()
            })
        );
        assert_eq!(
            nav_dot(PageId::ProfileVersions, None, &NavFacts::default()),
            None
        );
        assert_eq!(nav_dot(PageId::Stability, None, &with), None);
    }

    #[test]
    fn the_load_order_dot_prefers_what_the_page_reports() {
        let facts = NavFacts {
            order_errors: Some(4),
            ..NavFacts::default()
        };
        let problems = Attention {
            severity: Severity::Problem,
            count: 2,
        };
        assert_eq!(
            nav_dot(PageId::LoadOrder, Some(&problems), &facts),
            Some(NavDot {
                sev: Sev::Err,
                why: "2 problems".to_owned()
            })
        );
    }

    #[test]
    fn the_load_order_dot_falls_back_to_home_and_never_shows_zero() {
        let none = NavFacts::default();
        let three = NavFacts {
            order_errors: Some(3),
            ..NavFacts::default()
        };
        assert_eq!(
            nav_dot(PageId::LoadOrder, None, &three).map(|d| d.why),
            Some("3 warnings".to_owned())
        );
        let clean = NavFacts {
            order_errors: Some(0),
            ..NavFacts::default()
        };
        assert_eq!(nav_dot(PageId::LoadOrder, None, &clean), None);
        assert_eq!(nav_dot(PageId::LoadOrder, None, &none), None);
        assert_eq!(nav_dot(PageId::Lod, Some(&warn(0)), &none), None);
    }

    #[test]
    fn home_shows_no_dot_and_installed_shows_what_needs_attention() {
        let facts = NavFacts {
            order_errors: Some(2),
            update_available: true,
            ..NavFacts::default()
        };
        assert_eq!(nav_dot(PageId::Home, Some(&warn(2)), &facts), None);
        assert_eq!(
            nav_dot(PageId::Mods, Some(&warn(2)), &facts).map(|d| d.why),
            Some("2 warnings".to_owned())
        );
        let info = Attention {
            severity: Severity::Info,
            count: 1,
        };
        assert_eq!(nav_dot(PageId::Doctor, Some(&info), &facts), None);
    }

    #[test]
    fn the_system_dot_shows_only_when_an_update_is_known() {
        let known = NavFacts {
            update_available: true,
            ..NavFacts::default()
        };
        assert_eq!(
            nav_dot(PageId::Versions, None, &known).map(|d| d.why),
            Some("1 warning: An update is available".to_owned())
        );
        assert_eq!(nav_dot(PageId::Versions, None, &NavFacts::default()), None);
        assert_eq!(nav_dot(PageId::Mods, None, &known), None);
    }

    #[test]
    fn an_untested_setup_with_mods_on_puts_a_dot_on_stability_tests() {
        let untested = NavFacts {
            enabled_mods: Some(2),
            known_stable: Some(false),
            ..NavFacts::default()
        };
        assert_eq!(
            nav_dot(PageId::Stability, None, &untested).map(|d| d.why),
            Some("1 warning: This version is not tested yet".to_owned())
        );
        let stable = NavFacts {
            known_stable: Some(true),
            ..untested
        };
        assert_eq!(nav_dot(PageId::Stability, None, &stable), None);
    }

    #[test]
    fn the_groups_hold_every_page_once_in_the_demos_order_with_its_icon() {
        let groups = nav_groups(View::Page(PageId::Lod), |_| None, &[PageId::Benchmarks]);
        let heads: Vec<&str> = groups.iter().map(|g| g.head.as_str()).collect();
        assert_eq!(heads, ["PLAY", "MODS", "SYSTEM"]);
        let ids: Vec<&str> = groups
            .iter()
            .flat_map(|g| g.items.iter().map(|i| i.id.as_str()))
            .collect();
        let all: Vec<&str> = PageId::ALL.into_iter().map(nav_id).collect();
        assert_eq!(ids, all);
        let item = |id: &str| {
            groups
                .iter()
                .flat_map(|g| g.items.iter())
                .find(|i| i.id == id)
                .cloned()
                .unwrap()
        };
        assert!(item("lod").on && !item("home").on);
        assert!(item("benchmarks").busy && !item("lod").busy);
        assert_eq!(item("collections").icon, IconName::Box);
        assert_eq!(item("profile-versions").label, msg::PAGE_PROFILE_VERSIONS);
        for id in all {
            assert_eq!(page_of(id).map(nav_id), Some(id));
        }
        assert_eq!(page_of("nowhere"), None);
    }

    #[test]
    fn a_flow_is_marked_on_the_page_it_belongs_to_and_is_no_current_page() {
        let marked = |view| -> Vec<String> {
            nav_groups(view, |_| None, &[])
                .into_iter()
                .flat_map(|g| g.items)
                .filter(|i| i.on)
                .map(|i| i.id)
                .collect()
        };
        assert_eq!(marked(View::Flow(Flow::Ttw)), ["mods"]);
        assert_eq!(marked(View::Flow(Flow::LodSettings)), ["lod"]);
        assert_eq!(marked(View::Flow(Flow::Setup)), Vec::<String>::new());
        assert_eq!(current_id(View::Flow(Flow::Ttw)), "");
        assert_eq!(current_id(View::Page(PageId::Doctor)), "doctor");
    }
}
