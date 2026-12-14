// SPDX-License-Identifier: GPL-3.0-only
//! P3: one padding system. Every page fixture is rendered in the real shell and its layout is measured from what the
//! frame draws: the left and right edge of the page's blocks, the gap below the page header, the gap between cards
//! and between rows, the inset of rows inside a card and the height of a row, all against `raul_gui::layout`.
//!
//! Pages that are not converted to the shared blocks yet are named in [`NOT_CONVERTED`]. A page in the list must
//! still fail the measurement (the test fails when one already passes, so the list can only shrink), and a page not in
//! the list must pass. The setup wizard is never in the list.

use raul_testkit as _;

use eframe::egui::{self, Shape};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use raul_gui::jobs::Jobs;
use raul_gui::layout;
use raul_gui::pages;
use raul_gui::shell::App;
use raul_gui::theme;
use raul_ui_service::{Exec, Output};
use std::sync::Arc;

/// The pages (slugs of their fixtures) whose layout does not follow the constants yet. Remove a page from this list
/// when it is converted; do not add one.
const NOT_CONVERTED: &[&str] = &[];

const WINDOW: [f32; 2] = [1280.0, 800.0];
/// The height the measurement draws a page in: tall enough for the longest page, so every block is drawn. A card
/// that starts below the bottom of a short window is not drawn at all, and its rows would count as loose.
const MEASURE_HEIGHT: f32 = 3200.0;
/// The sidebar's column (`App.vue`: `grid-template-columns: 184px 1fr`).
const SIDEBAR: f32 = raul_gui::shell::frame::SIDEBAR_W;

/// The side padding of the page area beside the sidebar (`--gut`).
fn gut() -> f32 {
    raul_gui::shell::frame::gutter(WINDOW[0] - SIDEBAR)
}

/// The width the sidebar takes: the wizard has none.
fn sidebar(slug: &str) -> f32 {
    if slug == "setup" { 0.0 } else { SIDEBAR }
}

struct Quiet;

impl Exec for Quiet {
    fn run(&self, _: &[String]) -> Result<Output, String> {
        Ok(Output {
            code: Some(0),
            stdout: "{}".into(),
            stderr: String::new(),
        })
    }
}

#[derive(Clone, Copy, Debug)]
struct Block {
    rect: egui::Rect,
    /// A card (radius 16) or a row (radius 12).
    card: bool,
    /// A toolbar row (`.bar`: tabs, search and filters): as wide as its parts, so only its left edge is the page's.
    bar: bool,
}

fn flatten(shape: &Shape, out: &mut Vec<egui::epaint::RectShape>) {
    match shape {
        Shape::Rect(r) => out.push(r.clone()),
        Shape::Vec(v) => v.iter().for_each(|s| flatten(s, out)),
        _ => {}
    }
}

/// The blocks and the header tile the frame drew.
// The measurement reads every drawn shape once; splitting it would only move the same steps.
#[allow(clippy::too_many_lines)]
fn measure(
    h: &Harness<'_, App>,
    slug: &str,
) -> (Vec<Block>, Option<egui::Rect>, Option<egui::Rect>) {
    let sidebar = sidebar(slug);
    let t = theme::display(&h.ctx).tokens();
    let mut rects = Vec::new();
    for clipped in &h.output().shapes {
        flatten(&clipped.shape, &mut rects);
    }
    // A dialog (radius 20, a `raise` panel taller than a pill) is not the page: what it holds is left out.
    let dialogs: Vec<egui::Rect> = rects
        .iter()
        .filter(|r| {
            r.fill == t.raise.color()
                && r.corner_radius.nw == 20
                && r.rect.height() > 2.0 * layout::SEARCH_HEIGHT
                && r.rect.width() >= 300.0
        })
        .map(|r| r.rect)
        .collect();
    let rects: Vec<_> = rects
        .into_iter()
        .filter(|r| {
            !dialogs
                .iter()
                .any(|d| d.contains_rect(r.rect) && *d != r.rect)
        })
        .collect();
    // The floating bar (`UiActionBar`, the changes bar) is laid over the page: it is not one of the page's blocks. Its
    // card is its toolbar node, spread by the gaps the bar paints around it.
    let floating: Vec<egui::Rect> = h
        .query_all_by_role(egui::accesskit::Role::Toolbar)
        .map(|n| {
            n.rect().expand2(egui::vec2(
                raul_gui::ui::tokens::GAP_L,
                raul_gui::ui::tokens::GAP_M,
            ))
        })
        .collect();
    let rects: Vec<_> = rects
        .into_iter()
        .filter(|r| {
            !(r.fill == t.raise2.color()
                && floating.iter().any(|f| {
                    (f.min - r.rect.min).abs().max_elem() < 1.0
                        && (f.max - r.rect.max).abs().max_elem() < 1.0
                }))
        })
        .collect();
    let mut blocks = Vec::new();
    let mut stat_tiles: Vec<egui::Rect> = Vec::new();
    let mut tile = None;
    let mut steps = None;
    let mut pills = Vec::new();
    // A two-tab strip under the header (Game settings: Options and INI files) is narrower than a search field; it is a
    // toolbar pill only where it starts the page, HEADER_GAP under the header.
    let mut narrow = Vec::new();
    for r in rects {
        let radius = r.corner_radius.nw;
        let wide = r.rect.width() >= 300.0 && r.rect.left() >= sidebar;
        // The step bar of the flows is a card of its own (`.stp`), pinned above the step: not a block of the page.
        // It is at least the circle and its padding high, and less than a notice card (a tile and its padding).
        let step_bar = r.rect.height()
            >= layout::STEP_CIRCLE + 2.0 * layout::STEP_BAR_PADDING_Y - 0.5
            && r.rect.height() < layout::TILE + 2.0 * layout::CARD_PADDING_Y - 0.5;
        if step_bar
            && matches!(slug, "setup" | "ttw")
            && r.fill == t.raise.color()
            && radius == layout::STEP_BAR_RADIUS
            && wide
        {
            steps = Some(r.rect);
            continue;
        }
        // The Collections stat tiles (`.stiles .stile`): four narrow raised tiles that make one row of cards.
        if slug == "collections"
            && r.fill == t.raise2.color()
            && radius == layout::ROW_RADIUS
            && !wide
            && r.rect.left() >= sidebar
        {
            stat_tiles.push(r.rect);
        } else if r.fill == t.raise.color() && radius == layout::CARD_RADIUS && wide {
            blocks.push(Block {
                rect: r.rect,
                card: true,
                bar: false,
            });
        } else if (r.fill == t.raise2.color() || r.fill == t.sel.color())
            && radius == layout::ROW_RADIUS
            && wide
        {
            // A selected or open row (`.mrow.open`, a moved row in the sort preview) is a row filled `sel`.
            blocks.push(Block {
                rect: r.rect,
                card: false,
                bar: false,
            });
        } else if (r.fill == t.raise.color() || r.fill == t.raise2.color())
            && (r.rect.height() - layout::SEARCH_HEIGHT).abs() < 0.5
            && r.rect.width() >= 200.0
            && (radius == 20 || radius == 19 || radius == 21)
            && r.rect.left() >= sidebar
        {
            pills.push(r.rect);
        } else if (r.fill == t.raise.color() || r.fill == t.raise2.color())
            && (r.rect.height() - layout::SEARCH_HEIGHT).abs() < 0.5
            && r.rect.width() >= 150.0
            && (radius == 20 || radius == 19 || radius == 21)
            && r.rect.left() >= sidebar
        {
            narrow.push(r.rect);
        } else if r.fill == t.raise2.color()
            && (r.rect.width() - layout::HEADER_HEIGHT).abs() < 0.5
            && (r.rect.height() - layout::HEADER_HEIGHT).abs() < 0.5
            && r.rect.left() >= sidebar
        {
            tile = Some(r.rect);
        }
    }
    if let Some(tile) = tile {
        for p in narrow {
            let under_header = (p.top() - tile.bottom() - layout::HEADER_GAP).abs() < 0.6;
            let at_edge = (p.left() - (SIDEBAR + gut())).abs() < 0.6;
            if under_header && at_edge {
                pills.push(p);
            }
        }
    }
    // A toolbar row: the tab strip and the search field are pills `SEARCH_HEIGHT` high and at least 200 wide (a button is narrower); the ones that are not inside
    // a card or a row (a button of a row is such a pill too) are the page's own bars, and the pills of one row are
    // one bar.
    let mut pills: Vec<egui::Rect> = pills
        .into_iter()
        .filter(|p| !blocks.iter().any(|b| b.rect.contains_rect(*p)))
        .collect();
    pills.sort_by(|a, b| a.left().total_cmp(&b.left()));
    let mut bars: Vec<egui::Rect> = Vec::new();
    for p in pills {
        match bars
            .iter_mut()
            .find(|b| b.top() < p.bottom() && p.top() < b.bottom())
        {
            Some(b) => *b = b.union(p),
            None => bars.push(p),
        }
    }
    blocks.extend(bars.into_iter().map(|rect| Block {
        rect,
        card: true,
        bar: true,
    }));
    if let Some(first) = stat_tiles.first() {
        let row = stat_tiles.iter().fold(*first, |all, r| all.union(*r));
        blocks.push(Block {
            rect: row,
            card: true,
            bar: false,
        });
    }
    // What an open row holds (the opened line of a log, say) is part of that row, not a row of the card.
    let rows: Vec<egui::Rect> = blocks.iter().filter(|b| !b.card).map(|b| b.rect).collect();
    blocks.retain(|b| b.card || !rows.iter().any(|r| r.contains_rect(b.rect) && *r != b.rect));
    blocks.sort_by(|a, b| a.rect.top().total_cmp(&b.rect.top()));
    (blocks, tile, steps)
}

/// What is wrong with the layout, one line each; empty when it follows the constants.
#[allow(clippy::too_many_lines)]
fn problems(
    slug: &str,
    blocks: &[Block],
    tile: Option<egui::Rect>,
    steps: Option<egui::Rect>,
) -> Vec<String> {
    let mut out = Vec::new();
    let content = WINDOW[0] - sidebar(slug);
    let (left, right) = if slug == "setup" {
        let side = ((content - layout::WIZARD_WIDTH) / 2.0).max(raul_gui::ui::tokens::PAD);
        (sidebar(slug) + side, WINDOW[0] - side)
    } else {
        (SIDEBAR + gut(), WINDOW[0] - gut())
    };
    let inside = |outer: &Block, inner: &Block| {
        outer.rect.contains_rect(inner.rect) && outer.rect != inner.rect
    };
    let top_level: Vec<&Block> = blocks
        .iter()
        .filter(|b| !blocks.iter().any(|o| inside(o, b)))
        .collect();
    for b in &top_level {
        let wrong_right = !b.bar && (b.rect.right() - right).abs() > 0.6;
        if (b.rect.left() - left).abs() > 0.6 || wrong_right {
            out.push(format!(
                "a block spans {:.1} to {:.1}, the page's edges are {left:.1} and {right:.1}",
                b.rect.left(),
                b.rect.right()
            ));
        }
    }
    for pair in top_level.windows(2) {
        let gap = pair[1].rect.top() - pair[0].rect.bottom();
        let want = if pair[0].card || pair[1].card {
            layout::CARD_GAP
        } else {
            layout::ROWS_GAP
        };
        let both_rows = !pair[0].card && !pair[1].card;
        let both_cards = pair[0].card && pair[1].card;
        if (both_rows || both_cards) && (gap - want).abs() > 0.6 {
            out.push(format!(
                "{} {:.1} apart, not {want}",
                if both_cards {
                    "two cards are"
                } else {
                    "two rows are"
                },
                gap
            ));
        }
    }
    for card in blocks.iter().filter(|b| b.card) {
        for row in blocks.iter().filter(|r| !r.card && inside(card, r)) {
            let (l, r) = (
                row.rect.left() - card.rect.left(),
                card.rect.right() - row.rect.right(),
            );
            if (l - layout::SECTION_PADDING).abs() > 0.6
                || (r - layout::SECTION_PADDING).abs() > 0.6
            {
                out.push(format!(
                    "a row sits {l:.1} and {r:.1} in from its card, not {}",
                    layout::SECTION_PADDING
                ));
            }
        }
    }
    // Rows in one card follow each other ROWS_GAP apart.
    for card in blocks.iter().filter(|b| b.card) {
        let inner: Vec<&Block> = blocks
            .iter()
            .filter(|r| !r.card && inside(card, r))
            .collect();
        for pair in inner.windows(2) {
            let gap = pair[1].rect.top() - pair[0].rect.bottom();
            if pair[1].rect.top() >= pair[0].rect.bottom() && (gap - layout::ROWS_GAP).abs() > 0.6 {
                out.push(format!(
                    "two rows of a card are {gap:.1} apart, not {}",
                    layout::ROWS_GAP
                ));
            }
        }
    }
    for row in blocks.iter().filter(|b| !b.card) {
        if row.rect.height() < layout::ROW_MIN_HEIGHT - 0.6 {
            out.push(format!("a row is {:.1} high", row.rect.height()));
        }
    }
    // The step bar sits HEADER_GAP under the header, and the first block STEP_BAR_GAP under it.
    if let Some(bar) = steps {
        if let Some(tile) = tile {
            let gap = bar.top() - tile.bottom();
            if (gap - layout::HEADER_GAP).abs() > 0.6 {
                out.push(format!(
                    "the step bar is {gap:.1} under the header, not {}",
                    layout::HEADER_GAP
                ));
            }
        }
        // The wizard has a title between the bar and its first block, so only the pages are measured here.
        if let Some(first) = top_level
            .first()
            .filter(|b| tile.is_some() && b.rect.top() >= bar.bottom())
        {
            let gap = first.rect.top() - bar.bottom();
            if (gap - layout::STEP_BAR_GAP).abs() > 0.6 {
                out.push(format!(
                    "the first block is {gap:.1} under the step bar, not {}",
                    layout::STEP_BAR_GAP
                ));
            }
        }
    } else if let (Some(tile), Some(first)) = (tile, top_level.first())
        && first.rect.top() >= tile.bottom()
    {
        let gap = first.rect.top() - tile.bottom();
        if (gap - layout::HEADER_GAP).abs() > 0.6 {
            out.push(format!(
                "the first block is {gap:.1} under the header, not {}",
                layout::HEADER_GAP
            ));
        }
    }
    out.sort();
    out.dedup();
    out
}

#[test]
fn every_page_fixture_follows_the_layout_constants_or_is_on_the_list() {
    let mut report = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for fixture in pages::fixtures() {
        let slug = fixture.page.view().slug().to_owned();
        let name = fixture.name;
        let app = App::fixture(
            fixture,
            Jobs::new(Arc::new(Quiet)).scripted(&["config-list", "config-get", "mods-list"]),
        );
        let mut h = Harness::builder()
            .with_size([WINDOW[0], MEASURE_HEIGHT])
            .build_eframe(|cc| {
                raul_gui::set_up(&cc.egui_ctx);
                app
            });
        h.run_steps(5);
        let (blocks, tile, steps) = measure(&h, &slug);
        let found = problems(&slug, &blocks, tile, steps);
        if std::env::var_os("LAYOUT_PROBE").is_some() {
            eprintln!("PROBE {slug}/{name}: {} blocks, {found:?}", blocks.len());
        }
        for p in found {
            report.push((slug.clone(), format!("{slug}/{name}: {p}")));
        }
        seen.push(slug);
    }
    seen.sort();
    seen.dedup();
    let mut failing: Vec<String> = report.iter().map(|(s, _)| s.clone()).collect();
    failing.sort();
    failing.dedup();
    let mut wrong = Vec::new();
    for slug in &failing {
        if !NOT_CONVERTED.contains(&slug.as_str()) {
            wrong.extend(
                report
                    .iter()
                    .filter(|(s, _)| s == slug)
                    .map(|(_, line)| line.clone()),
            );
        }
    }
    for listed in NOT_CONVERTED {
        assert!(
            seen.iter().any(|s| s == listed),
            "{listed} is on the list but has no fixture"
        );
        assert!(
            failing.iter().any(|s| s == listed),
            "{listed} already follows the layout constants: remove it from NOT_CONVERTED"
        );
    }
    assert!(
        !NOT_CONVERTED.contains(&"setup"),
        "the setup wizard is converted"
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The top of the action bar in the 1280 by 800 window: the content area ends a footer above the window's bottom,
/// and the bar floats `ABAR_BOTTOM` above that, `ABAR_HEIGHT` high.
const BAR_TOP: f32 =
    WINDOW[1] - raul_gui::ui::footer::HEIGHT - layout::ABAR_BOTTOM - layout::ABAR_HEIGHT;

#[test]
fn the_end_of_every_page_can_be_scrolled_clear_of_the_action_bar() {
    let mut behind = Vec::new();
    for fixture in pages::fixtures() {
        let slug = fixture.page.view().slug().to_owned();
        let name = fixture.name;
        // A dialog over the page dims what is behind it: the page is not scrolled there, so it is not measured.
        if name == "bug-report" {
            continue;
        }
        let app = App::fixture(
            fixture,
            Jobs::new(Arc::new(Quiet)).scripted(&["config-list", "config-get", "mods-list"]),
        );
        let mut h = Harness::builder().with_size(WINDOW).build_eframe(|cc| {
            raul_gui::set_up(&cc.egui_ctx);
            app
        });
        h.run_steps(5);
        h.hover_at(egui::pos2(700.0, 400.0));
        for _ in 0..40 {
            h.event(egui::Event::MouseWheel {
                unit: egui::MouseWheelUnit::Point,
                delta: egui::vec2(0.0, -400.0),
                phase: egui::TouchPhase::Move,
                source: egui::MouseWheelSource::Wheel,
                modifiers: egui::Modifiers::default(),
            });
            h.run_steps(2);
        }
        let (blocks, _, _) = measure(&h, &slug);
        let lowest = blocks
            .iter()
            .map(|b| b.rect.bottom())
            .fold(0.0_f32, f32::max);
        if lowest > BAR_TOP + 0.5 {
            behind.push(format!(
                "{slug}/{name}: the last block ends at {lowest:.0}, the action bar starts at {BAR_TOP:.0}"
            ));
        }
    }
    assert!(behind.is_empty(), "{}", behind.join("\n"));
}
