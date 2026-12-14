// SPDX-License-Identifier: GPL-3.0-only
//! The port of `grid.ts`: THE row grid. One list of parts decides the columns of a list: its group header, its column
//! header row and every row in it use the same grid, so handle, number, name, tags, meta, bar, actions, switch, menu
//! and fold line up. A group provides its parts to the rows inside it ([`with_row_parts`]); a row outside a group uses
//! its own.

use super::context;
use eframe::egui;

/// The width of one column: what the demo writes as a CSS track.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Track {
    /// A fixed width in CSS px (`'24px'`).
    Px(f32),
    /// As wide as the widest content of the column (`'max-content'`).
    MaxContent,
    /// The room that is left (`minmax(0,1fr)`): the name column.
    Fr,
}

impl Track {
    /// The track as the demo writes it in `grid-template-columns`.
    pub fn css(self) -> String {
        match self {
            Track::Px(px) => format!("{px}px"),
            Track::MaxContent => "max-content".to_owned(),
            Track::Fr => "minmax(0,1fr)".to_owned(),
        }
    }
}

/// The parts a list's rows have (`RowParts` in `grid.ts`). The name column is always there.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RowParts {
    /// The drag handle.
    pub grip: bool,
    /// The row number.
    pub num: bool,
    /// The width of the leading icon column.
    pub lead: Option<Track>,
    /// The width of the tags column.
    pub tags: Option<Track>,
    /// The width of each meta column.
    pub meta: Vec<Track>,
    /// The width of the bar column.
    pub bar: Option<Track>,
    /// The width of the actions column.
    pub acts: Option<Track>,
    /// The switch.
    pub sw: bool,
    /// The menu button.
    pub menu: bool,
    /// The fold chevron.
    pub chev: bool,
}

/// A named column of the grid (`Part` in `grid.ts`); the meta columns are numbered instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Part {
    /// The drag handle, 16 px.
    Grip,
    /// The row number, 30 px.
    Num,
    /// The leading icon.
    Lead,
    /// The name, which takes the room that is left.
    Name,
    /// The tags.
    Tags,
    /// The bar.
    Bar,
    /// The actions.
    Acts,
    /// The switch, 48 px.
    Sw,
    /// The menu button, 32 px.
    Menu,
    /// The fold chevron, 28 px.
    Chev,
}

/// The width of the grip column.
pub const GRIP: f32 = 16.0;
/// The width of the number column.
pub const NUM: f32 = 30.0;
/// The width of the switch column.
pub const SW: f32 = 48.0;
/// The width of the menu column.
pub const MENU: f32 = 32.0;
/// The width of the chevron column.
pub const CHEV: f32 = 28.0;

/// The columns a list of parts makes (`Grid` in `grid.ts`).
#[derive(Debug, Clone, PartialEq)]
pub struct Grid {
    /// The width of every column, left to right.
    pub template: Vec<Track>,
    /// The 1-based column of each part the grid has.
    pub col: Vec<(Part, usize)>,
    /// The 1-based column of each meta column.
    pub meta: Vec<usize>,
    /// How many columns there are.
    pub count: usize,
}

impl Grid {
    /// The 1-based column of `part`, when the grid has it.
    pub fn col(&self, part: Part) -> Option<usize> {
        self.col.iter().find(|(p, _)| *p == part).map(|(_, n)| *n)
    }

    /// The grid as the demo writes it in `grid-template-columns`.
    pub fn template_css(&self) -> String {
        let tracks: Vec<String> = self.template.iter().copied().map(Track::css).collect();
        tracks.join(" ")
    }

    /// Where each column lies in a row `width` wide with `gap` between the columns, as offsets from the row's left
    /// edge. `content` gives the widest content of a `max-content` column by its 0-based index; the name column
    /// takes what is left, and never less than nothing.
    pub fn columns(
        &self,
        width: f32,
        gap: f32,
        content: impl Fn(usize) -> f32,
    ) -> Vec<egui::Rangef> {
        let widths: Vec<Option<f32>> = self
            .template
            .iter()
            .enumerate()
            .map(|(i, track)| match track {
                Track::Px(px) => Some(*px),
                Track::MaxContent => Some(content(i).max(0.0)),
                Track::Fr => None,
            })
            .collect();
        let gaps = gap * self.count.saturating_sub(1) as f32;
        let fixed: f32 = widths.iter().flatten().sum();
        let shares = widths.iter().filter(|w| w.is_none()).count().max(1) as f32;
        let share = ((width - gaps - fixed) / shares).max(0.0);
        let mut left = 0.0;
        widths
            .into_iter()
            .map(|w| {
                let range = egui::Rangef::new(left, left + w.unwrap_or(share));
                left = range.max + gap;
                range
            })
            .collect()
    }
}

/// The status rows of a Setup step: a leading status icon, the status at the end, and room for one action
/// (`STEP_ROW` in `grid.ts`).
pub fn step_row() -> RowParts {
    RowParts {
        lead: Some(Track::Px(24.0)),
        meta: vec![Track::MaxContent],
        acts: Some(Track::MaxContent),
        ..RowParts::default()
    }
}

/// `rowGrid`: the columns of `p`.
pub fn row_grid(p: &RowParts) -> Grid {
    fn add(grid: &mut Grid, part: Part, width: Track) {
        grid.template.push(width);
        grid.col.push((part, grid.template.len()));
    }
    let mut grid = Grid {
        template: Vec::new(),
        col: Vec::new(),
        meta: Vec::new(),
        count: 0,
    };
    if p.grip {
        add(&mut grid, Part::Grip, Track::Px(GRIP));
    }
    if p.num {
        add(&mut grid, Part::Num, Track::Px(NUM));
    }
    if let Some(lead) = p.lead {
        add(&mut grid, Part::Lead, lead);
    }
    add(&mut grid, Part::Name, Track::Fr);
    if let Some(tags) = p.tags {
        add(&mut grid, Part::Tags, tags);
    }
    for m in &p.meta {
        grid.template.push(*m);
        grid.meta.push(grid.template.len());
    }
    if let Some(bar) = p.bar {
        add(&mut grid, Part::Bar, bar);
    }
    if let Some(acts) = p.acts {
        add(&mut grid, Part::Acts, acts);
    }
    if p.sw {
        add(&mut grid, Part::Sw, Track::Px(SW));
    }
    if p.menu {
        add(&mut grid, Part::Menu, Track::Px(MENU));
    }
    if p.chev {
        add(&mut grid, Part::Chev, Track::Px(CHEV));
    }
    grid.count = grid.template.len();
    grid
}

/// The tag a group's parts are provided under (`ROW_PARTS` in `grid.ts`).
const ROW_PARTS: &str = "raul-ui-row-parts";

/// A group provides `parts` to the rows `add` draws.
pub fn with_row_parts<R>(
    ui: &mut egui::Ui,
    parts: RowParts,
    add: impl FnOnce(&mut egui::Ui) -> R,
) -> R {
    context::provide(ui, ROW_PARTS, parts, add)
}

/// The parts the group around `ui` provided, if any.
pub fn row_parts(ui: &egui::Ui) -> Option<RowParts> {
    context::inject::<RowParts>(ui, ROW_PARTS)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::testing;

    fn full() -> RowParts {
        RowParts {
            grip: true,
            num: true,
            lead: Some(Track::Px(24.0)),
            tags: Some(Track::Px(200.0)),
            meta: vec![Track::Px(90.0), Track::MaxContent],
            bar: Some(Track::Px(260.0)),
            acts: Some(Track::MaxContent),
            sw: true,
            menu: true,
            chev: true,
        }
    }

    #[test]
    fn the_name_alone_is_one_column() {
        let g = row_grid(&RowParts::default());
        assert_eq!(g.template_css(), "minmax(0,1fr)");
        assert_eq!(g.col(Part::Name), Some(1));
        assert_eq!(g.col(Part::Grip), None);
        assert!(g.meta.is_empty());
        assert_eq!(g.count, 1);
    }

    #[test]
    fn every_part_gets_its_column_in_the_demos_order() {
        let g = row_grid(&full());
        assert_eq!(
            g.template_css(),
            "16px 30px 24px minmax(0,1fr) 200px 90px max-content 260px max-content 48px 32px 28px"
        );
        let order = [
            Part::Grip,
            Part::Num,
            Part::Lead,
            Part::Name,
            Part::Tags,
            Part::Bar,
            Part::Acts,
            Part::Sw,
            Part::Menu,
            Part::Chev,
        ];
        let cols: Vec<usize> = order.iter().filter_map(|p| g.col(*p)).collect();
        assert_eq!(cols, [1, 2, 3, 4, 5, 8, 9, 10, 11, 12]);
        assert_eq!(g.meta, [6, 7]);
        assert_eq!(g.count, 12);
    }

    #[test]
    fn the_step_row_is_an_icon_the_name_a_status_and_an_action() {
        let g = row_grid(&step_row());
        assert_eq!(
            g.template_css(),
            "24px minmax(0,1fr) max-content max-content"
        );
        assert_eq!(g.col(Part::Acts), Some(4));
        assert_eq!(g.meta, [3]);
    }

    #[test]
    fn the_columns_share_the_width_and_the_name_takes_the_rest() {
        let g = row_grid(&step_row());
        let cols = g.columns(400.0, 8.0, |i| if i == 2 { 60.0 } else { 100.0 });
        let spans: Vec<(f32, f32)> = cols.iter().map(|r| (r.min, r.max)).collect();
        assert_eq!(
            spans,
            [(0.0, 24.0), (32.0, 224.0), (232.0, 292.0), (300.0, 400.0)]
        );
        // Too narrow: the name gets nothing, the fixed columns keep their widths.
        let tight = g.columns(100.0, 8.0, |_| 50.0);
        assert!((tight[1].max - tight[1].min).abs() < f32::EPSILON);
        assert!((tight[3].max - tight[3].min - 50.0).abs() < f32::EPSILON);
    }

    #[test]
    fn a_group_provides_its_parts_to_the_rows_inside_it() {
        let seen = testing::probe(|ui| {
            let outside = row_parts(ui);
            let inside =
                with_row_parts(ui, step_row(), |ui| ui.horizontal(|ui| row_parts(ui)).inner);
            (outside, inside)
        });
        assert_eq!(seen, (None, Some(step_row())));
    }
}
