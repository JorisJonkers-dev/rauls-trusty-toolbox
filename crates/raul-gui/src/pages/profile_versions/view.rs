// SPDX-License-Identifier: GPL-3.0-only
//! What the Versions page shows, as plain data: built from the page's state once a frame, drawn by `slots.rs`, which
//! answers with [`Act`]s. Nothing here draws, so what is listed, in which order, on which page and with which words is
//! tested without a window (`VersionsPage.vue`).

use super::{
    CURRENT, DELETE_OK, DELETE_ROWS, DELETE_TITLE, DELETED, NOT_TESTED, PAGE_TITLE, REVERT_OK,
    REVERT_TITLE, STABLE, STATUS_ALL, THIS_VERSION, USE_OK, USE_TITLE,
};
use crate::pages::parts::confirm::{Confirm, Line, More};
use crate::ui::pager::PAGE_SIZES;
use crate::ui::types::{ListState, SortDir};
use raul_ui_model::pages::profile_versions::{
    Listed, Saved, delete_cost, header_line, mods_line, revert_body, saved_on, version_size,
};

/// The key of the sort by the date a version was saved.
pub const SORT_TIME: &str = "t";
/// The key of the sort by what a test said.
pub const SORT_STATE: &str = "state";
/// The key of the sort by the size on disk.
pub const SORT_SIZE: &str = "size";
/// The key of the status filter in [`ListState::x`].
pub const FILTER_KEY: &str = "v";
/// The status filter's values.
pub const ANY: &str = "all";
/// Versions that passed a stability test.
pub const PASS: &str = "pass";
/// Versions no test passed on.
pub const UNTESTED: &str = "untested";

/// The list as the page opens it: newest first, no search, any status.
pub fn fresh_list() -> ListState {
    ListState {
        s: SORT_TIME.to_owned(),
        d: SortDir::Desc,
        ..ListState::default()
    }
}

/// The status filter's choices, as the page's select lists them: the value and its words.
pub const STATUSES: [(&str, &str); 3] = [(ANY, STATUS_ALL), (PASS, STABLE), (UNTESTED, NOT_TESTED)];

/// The words of the filter `value`.
pub fn status_words(value: &str) -> &'static str {
    STATUSES
        .iter()
        .find(|(v, _)| *v == value)
        .map_or(STATUS_ALL, |(_, words)| words)
}

/// The value of the filter called `words`.
pub fn status_value(words: &str) -> &'static str {
    STATUSES
        .iter()
        .find(|(_, w)| *w == words)
        .map_or(ANY, |(v, _)| v)
}

/// The filter a list has now.
pub fn status_of(list: &ListState) -> &str {
    list.x.get(FILTER_KEY).map_or(ANY, String::as_str)
}

/// Whether `version` shows under the filter and the search of `list`.
fn shown(version: &Saved, list: &ListState) -> bool {
    let by_status = match status_of(list) {
        PASS => version.stable,
        UNTESTED => !version.stable,
        _ => true,
    };
    let q = list.q.trim().to_lowercase();
    by_status
        && (q.is_empty()
            || version.name.to_lowercase().contains(&q)
            || saved_on(version.saved_at).to_lowercase().contains(&q))
}

/// The versions the search and the filter let through, in the order the list is sorted in.
pub fn ordered<'a>(listed: &'a Listed, list: &ListState) -> Vec<&'a Saved> {
    let mut rows: Vec<&Saved> = listed.versions.iter().filter(|v| shown(v, list)).collect();
    // The newest first among versions the sort cannot tell apart.
    rows.sort_by_key(|v| std::cmp::Reverse(v.saved_at));
    match list.s.as_str() {
        SORT_STATE => rows.sort_by_key(|v| !v.stable),
        SORT_SIZE => rows.sort_by_key(|v| v.bytes),
        SORT_TIME => rows.sort_by_key(|v| v.saved_at),
        _ => {}
    }
    if list.d == SortDir::Desc {
        rows.reverse();
    }
    rows
}

/// The rows a page of `size` holds, for the wanted `page` (from 0), which ends at the last page when it is past it.
pub fn page_of<T>(rows: &[T], page: usize, size: usize) -> &[T] {
    let size = size.max(1);
    let pages = rows.len().div_ceil(size).max(1);
    let from = page.min(pages - 1) * size;
    &rows[from..rows.len().min(from + size)]
}

/// How many versions the bar says: all of them with their size, or the part the search and the filter let through.
pub fn count_text(listed: &Listed, shown: usize) -> String {
    if shown == listed.versions.len() {
        header_line(shown, listed.total_bytes())
    } else {
        format!("{shown} of {}", listed.versions.len())
    }
}

/// One version of the list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowView {
    /// The id the commands take.
    pub id: String,
    /// The name the person gave it.
    pub name: String,
    /// The date and what it holds.
    pub sub: String,
    /// The Profile is on it.
    pub current: bool,
    /// It passed a stability test.
    pub stable: bool,
    /// Its size on disk.
    pub size: String,
    /// What the size says on hover.
    pub share: String,
    /// It was saved after the current version: going to it is "Use this version", not a restore.
    pub later: bool,
}

impl RowView {
    /// The line under the name when the window has no room for the tag and the columns: they move into it.
    pub fn narrow_sub(&self) -> String {
        let mut parts = Vec::new();
        if self.current {
            parts.push(CURRENT);
        }
        parts.push(if self.stable { STABLE } else { NOT_TESTED });
        let mut line = parts.join(" \u{b7} ");
        line.push_str(" \u{b7} ");
        line.push_str(&self.sub);
        line.push_str(" \u{b7} ");
        line.push_str(&self.size);
        line
    }
}

fn row_of(listed: &Listed, version: &Saved) -> RowView {
    let later = listed
        .current
        .as_ref()
        .is_some_and(|c| version.saved_at > c.saved_at);
    RowView {
        id: version.id.clone(),
        name: version.name.clone(),
        sub: format!(
            "{} \u{b7} {}",
            saved_on(version.saved_at),
            mods_line(version)
        ),
        current: listed.is_current(&version.id),
        stable: version.stable,
        size: version_size(version.bytes),
        share: delete_cost(version.bytes),
        later,
    }
}

/// What the page bar says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BarView {
    /// "Versions of <Profile>", or the page's name while there is no Profile to name.
    pub title: String,
    /// How many versions, once read.
    pub count: Option<String>,
    /// Whether the version the Profile is on passed a test; `None` when it is on none.
    pub stable: Option<bool>,
    /// "Create version…" can be pressed.
    pub can_create: bool,
    /// The search and the filter show (there is a version to look through).
    pub searchable: bool,
    /// The search text.
    pub query: String,
    /// The status filter's value.
    pub status: String,
}

/// What went wrong in the list, as the page says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProblemView {
    /// What did not happen.
    pub what: String,
    /// What it means.
    pub detail: String,
    /// The line that says why.
    pub cause: String,
}

/// The list of versions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListView {
    /// The rows of the page that shows.
    pub rows: Vec<RowView>,
    /// How many versions the search and the filter let through, over every page.
    pub total: usize,
    /// There is no version at all (not: none matches).
    pub none: bool,
    /// The search, the filter and the sort the rows are in.
    pub list: ListState,
    /// The page that shows (from 0) and how many rows a page holds.
    pub page: usize,
    /// The rows a page holds.
    pub size: usize,
}

/// The body of the page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Body {
    /// The versions are being read.
    Reading,
    /// There is no Instance to read them from.
    NoInstance,
    /// The read failed.
    Failed(ProblemView),
    /// The versions.
    List(ListView),
}

/// The question the page asks before it changes the Profile.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Go back to a version that is older than the one the Profile is on.
    Revert,
    /// Go to a version saved after the one the Profile is on.
    Use,
    /// Delete a version.
    Delete,
}

/// The confirmation that asks it, for the version `version` of `listed`.
pub fn confirm_of(kind: Kind, listed: &Listed, version: &Saved) -> Confirm {
    let name = &version.name;
    let body = revert_body(name, listed.changed == Some(true));
    match kind {
        Kind::Revert => Confirm {
            title: REVERT_TITLE.replace("{name}", name),
            text: body,
            more: Vec::new(),
            ok: REVERT_OK.to_owned(),
            danger: false,
        },
        Kind::Use => Confirm {
            title: USE_TITLE.replace("{name}", name),
            text: body,
            more: Vec::new(),
            ok: USE_OK.to_owned(),
            danger: false,
        },
        Kind::Delete => Confirm {
            title: DELETE_TITLE.replace("{name}", name),
            text: delete_cost(version.bytes),
            more: vec![More::Rows {
                label: DELETE_ROWS.to_owned(),
                rows: vec![Line {
                    name: THIS_VERSION.to_owned(),
                    note: DELETED.to_owned(),
                }],
            }],
            ok: DELETE_OK.to_owned(),
            danger: true,
        },
    }
}

/// Everything one frame of the page draws.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    /// The bar.
    pub bar: BarView,
    /// The body.
    pub body: Body,
    /// The open question.
    pub ask: Option<Confirm>,
    /// A change runs: its buttons wait.
    pub busy: bool,
    /// What the last change or read could not do.
    pub problem: Option<ProblemView>,
    /// The "Not tested yet" bar, with whether there is a stable version to go back to.
    pub snack: Option<bool>,
}

/// The title of the bar for the Profile `profile`.
pub fn title_of(profile: Option<&str>) -> String {
    profile.map_or_else(
        || PAGE_TITLE.to_owned(),
        |name| format!("{PAGE_TITLE} of {name}"),
    )
}

/// The body for a read list under the search, the filter, the sort and the page of the person.
pub fn list_view(listed: &Listed, list: &ListState, page: usize, size: usize) -> ListView {
    let all = ordered(listed, list);
    let rows = page_of(&all, page, size)
        .iter()
        .map(|v| row_of(listed, v))
        .collect();
    ListView {
        rows,
        total: all.len(),
        none: listed.versions.is_empty(),
        list: list.clone(),
        page,
        size,
    }
}

/// The page size the person starts with.
pub const DEFAULT_SIZE: usize = PAGE_SIZES[0];

/// What the person did in the page this frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    /// "Create version…".
    Create,
    /// The search text changed.
    Search(String),
    /// A status was chosen, by its value.
    Status(String),
    /// A column header sorted the list.
    Sort(ListState),
    /// The pager moved to a page, or changed how many rows a page holds.
    Page(usize, usize),
    /// A button of a row asked a question about the version with this id.
    Ask(Kind, String),
    /// The question was answered.
    Answer(crate::pages::parts::confirm::Answer),
    /// "Compare": the pictures of the versions.
    Compare,
    /// The "Not tested yet" bar was answered.
    Snack(crate::pages::parts::rec_snack::Answer),
}

#[cfg(test)]
mod tests {
    use super::*;
    use raul_ui_model::pages::profile_versions::parse_list;

    fn version(id: &str, at: i64, bytes: u64, stable: bool) -> String {
        format!(
            r#"{{"id":"{id}","name":"Name {id}","saved_at":{at},"signature":"s{id}","bytes":{bytes},"stable":{stable},"mods":4,"enabled":3,"plugins":14,"tale":false}}"#
        )
    }

    /// Three versions: "a" is the oldest and the smallest, "c" the newest and the one tested stable. "b" is current.
    fn listed() -> Listed {
        let text = format!(
            r#"{{"profile":"Default","current":{b},"changed":true,"versions":[{a},{b},{c}]}}"#,
            a = version("a", 1_794_657_600, 5_000, false),
            b = version("b", 1_794_657_700, 300_000_000, false),
            c = version("c", 1_794_657_800, 900_000_000, true),
        );
        parse_list(&text).expect("a list")
    }

    fn names(listed: &Listed, list: &ListState) -> Vec<String> {
        ordered(listed, list).iter().map(|v| v.id.clone()).collect()
    }

    #[test]
    fn the_list_opens_newest_first_and_a_second_press_turns_it() {
        let listed = listed();
        let mut list = fresh_list();
        assert_eq!(names(&listed, &list), ["c", "b", "a"]);
        list.d = SortDir::Asc;
        assert_eq!(names(&listed, &list), ["a", "b", "c"]);
    }

    #[test]
    fn the_columns_sort_by_status_and_by_size() {
        let listed = listed();
        let mut list = fresh_list();
        list.s = SORT_SIZE.to_owned();
        assert_eq!(names(&listed, &list), ["c", "b", "a"]);
        list.d = SortDir::Asc;
        assert_eq!(names(&listed, &list), ["a", "b", "c"]);
        list.s = SORT_STATE.to_owned();
        // Stable first when ascending, the rest newest first.
        assert_eq!(names(&listed, &list), ["c", "b", "a"]);
        list.d = SortDir::Desc;
        assert_eq!(names(&listed, &list), ["a", "b", "c"]);
        list.s = "something else".to_owned();
        list.d = SortDir::Asc;
        assert_eq!(
            names(&listed, &list),
            ["c", "b", "a"],
            "the unknown keeps the date order"
        );
    }

    #[test]
    fn the_search_looks_at_the_name_and_the_date_and_the_filter_at_the_test() {
        let listed = listed();
        let mut list = fresh_list();
        list.q = "  NAME b ".to_owned();
        assert_eq!(names(&listed, &list), ["b"]);
        list.q = saved_on(1_794_657_600);
        assert_eq!(
            names(&listed, &list),
            ["c", "b", "a"],
            "all three share the day"
        );
        list.q = "zzz".to_owned();
        assert_eq!(names(&listed, &list), Vec::<String>::new());
        list.q.clear();
        list.x.insert(FILTER_KEY.to_owned(), PASS.to_owned());
        assert_eq!(names(&listed, &list), ["c"]);
        list.x.insert(FILTER_KEY.to_owned(), UNTESTED.to_owned());
        assert_eq!(names(&listed, &list), ["b", "a"]);
        assert_eq!(status_of(&list), UNTESTED);
        assert_eq!(status_of(&fresh_list()), ANY);
    }

    #[test]
    fn a_status_is_said_in_words_and_read_back_from_them() {
        for (value, words) in STATUSES {
            assert_eq!(status_words(value), words);
            assert_eq!(status_value(words), value);
        }
        assert_eq!(status_words("nothing"), STATUS_ALL);
        assert_eq!(status_value("nothing"), ANY);
    }

    #[test]
    fn a_page_holds_its_rows_and_a_page_past_the_end_is_the_last() {
        let rows: Vec<u32> = (0..12).collect();
        assert_eq!(page_of(&rows, 0, 10).len(), 10);
        assert_eq!(page_of(&rows, 1, 10), [10, 11]);
        assert_eq!(page_of(&rows, 7, 10), [10, 11]);
        assert_eq!(page_of(&rows, 0, 0), [0], "a size of nothing holds one row");
        assert_eq!(page_of::<u32>(&[], 3, 10), &[] as &[u32]);
    }

    #[test]
    fn the_count_is_the_whole_list_or_the_part_that_shows() {
        let listed = listed();
        assert_eq!(count_text(&listed, 3), header_line(3, listed.total_bytes()));
        assert_eq!(count_text(&listed, 1), "1 of 3");
    }

    #[test]
    fn a_row_says_what_it_is_and_what_going_to_it_means() {
        let listed = listed();
        let view = list_view(&listed, &fresh_list(), 0, 10);
        assert_eq!(view.total, 3);
        assert!(!view.none);
        let ids: Vec<&str> = view.rows.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, ["c", "b", "a"]);
        let (c, b, a) = (&view.rows[0], &view.rows[1], &view.rows[2]);
        assert!(
            c.later && !c.current && c.stable,
            "c came after the current one"
        );
        assert!(b.current && !b.later, "b is the current one");
        assert!(!a.later && !a.current, "a is older");
        assert_eq!(a.size, "< 0.1 GB");
        assert_eq!(a.share, delete_cost(5_000));
        assert_eq!(
            b.narrow_sub(),
            format!(
                "{CURRENT} \u{b7} {NOT_TESTED} \u{b7} {} \u{b7} {}",
                b.sub, b.size
            )
        );
        assert!(c.narrow_sub().starts_with(STABLE));
    }

    #[test]
    fn a_profile_without_a_version_has_no_row_and_says_so() {
        let listed =
            parse_list(r#"{"profile":"Default","current":null,"versions":[]}"#).expect("a list");
        let view = list_view(&listed, &fresh_list(), 0, 10);
        assert!(view.none && view.rows.is_empty() && view.total == 0);
    }

    #[test]
    fn each_question_names_the_version_and_a_delete_says_what_goes() {
        let listed = listed();
        let version = &listed.versions[0];
        let revert = confirm_of(Kind::Revert, &listed, version);
        assert_eq!(revert.title, "Restore Name a?");
        assert_eq!(revert.ok, REVERT_OK);
        assert!(!revert.danger);
        assert!(
            revert
                .text
                .contains("changes since the current version are dropped")
        );
        let go = confirm_of(Kind::Use, &listed, version);
        assert_eq!(go.ok, USE_OK);
        assert!(go.title.contains("Name a"));
        let delete = confirm_of(Kind::Delete, &listed, version);
        assert!(delete.danger);
        assert_eq!(delete.ok, DELETE_OK);
        assert_eq!(delete.text, delete_cost(5_000));
        assert_eq!(
            delete.more,
            vec![More::Rows {
                label: DELETE_ROWS.to_owned(),
                rows: vec![Line {
                    name: THIS_VERSION.to_owned(),
                    note: DELETED.to_owned()
                }]
            }]
        );
    }

    #[test]
    fn the_bar_names_the_profile_and_the_waiting_words_say_which_wait() {
        assert_eq!(title_of(Some("Hardcore")), "Versions of Hardcore");
        assert_eq!(title_of(None), PAGE_TITLE);
        assert_eq!(DEFAULT_SIZE, 10);
    }
}
