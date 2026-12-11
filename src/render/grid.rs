//! gear.svg: the contribution graph with the gear grinding through it.
//! Pure CSS @keyframes (no SMIL, no JS) so it animates inside GitHub's <img>.

use chrono::Datelike;

use super::gear::gear_svg;
use super::{EMPTY, FLASH, LEVELS, MUTED, SANS, open};
use crate::model::{Grid, Pos};
use crate::route;
use crate::timeline::Timeline;

pub const HEIGHT: u32 = 150;
pub const CELL: f64 = 12.0;
pub const PITCH: f64 = 15.0;
pub const LEFT: f64 = 29.0;
pub const TOP: f64 = 32.0;
pub const GEAR_R: f64 = 12.0;
pub const SPIN_MS: u32 = 1200;
pub const LABEL: &str = "Contribution graph with a rust-colored gear grinding every day that has commits";

/// Pixel center of a grid position (works off-grid too).
pub fn center(p: Pos) -> (f64, f64) {
    (LEFT + p.x as f64 * PITCH + CELL / 2.0, TOP + p.y as f64 * PITCH + CELL / 2.0)
}

/// Indices of `steps` where the gear starts, turns or stops; straight runs in
/// between are interpolated by the browser.
pub fn turning_points(steps: &[Pos]) -> Vec<usize> {
    let last = steps.len().saturating_sub(1);
    (0..steps.len())
        .filter(|&i| {
            if i == 0 || i == last {
                return true;
            }
            let before = (steps[i].x - steps[i - 1].x, steps[i].y - steps[i - 1].y);
            let after = (steps[i + 1].x - steps[i].x, steps[i + 1].y - steps[i].y);
            before != after
        })
        .collect()
}

pub fn render(grid: &Grid) -> String {
    let route = route::plan(grid);
    let tl = Timeline::new(route.steps.len() - 1);
    let cycle = format!("{:.0}ms", tl.total_ms);

    let mut step_of = vec![None; grid.cells.len()];
    for &(cell, step) in &route.eaten {
        step_of[cell] = Some(step);
    }

    // --- stylesheet ---
    let mut css = format!(
        ".e{{animation:{cycle} linear infinite}}\
         .mv{{animation:mv {cycle} linear infinite}}\
         .sp{{animation:sp {SPIN_MS}ms linear infinite;transform-box:fill-box;transform-origin:50% 50%}}\
         @keyframes sp{{to{{transform:rotate(360deg)}}}}"
    );
    css.push_str("@keyframes mv{");
    for i in turning_points(&route.steps) {
        let (x, y) = center(route.steps[i]);
        css.push_str(&format!(
            "{:.3}%{{transform:translate({x:.2}px,{y:.2}px)}}",
            tl.pct(tl.at_step(i))
        ));
    }
    let (ex, ey) = center(*route.steps.last().expect("route has a start"));
    css.push_str(&format!("100%{{transform:translate({ex:.2}px,{ey:.2}px)}}}}"));
    for (i, cell) in grid.cells.iter().enumerate() {
        if let Some(step) = step_of[i] {
            let [a, b, c, d, e] = tl.cell_keyframes(step, cell.col, grid.cols);
            let level = LEVELS[cell.level as usize];
            css.push_str(&format!(
                "@keyframes k{i}{{0%,{a:.3}%{{fill:{level}}}{b:.3}%{{fill:{FLASH}}}{c:.3}%,{d:.3}%{{fill:{EMPTY}}}{e:.3}%,100%{{fill:{level}}}}}"
            ));
        }
    }

    // --- elements ---
    let mut svg = open(HEIGHT, LABEL, &css);
    for cell in &grid.cells {
        if cell.date.day() == 1 && cell.col + 2 <= grid.cols {
            svg.push_str(&format!(
                "<text x=\"{:.0}\" y=\"24\" fill=\"{MUTED}\" font-family=\"{SANS}\" font-size=\"10\">{}</text>\n",
                LEFT + cell.col as f64 * PITCH,
                cell.date.format("%b"),
            ));
        }
    }
    for (i, cell) in grid.cells.iter().enumerate() {
        let (cx, cy) = center(cell.pos());
        let (x, y) = (cx - CELL / 2.0, cy - CELL / 2.0);
        let anim = if step_of[i].is_some() {
            format!(" class=\"e\" style=\"animation-name:k{i}\"")
        } else {
            String::new()
        };
        svg.push_str(&format!(
            "<rect{anim} x=\"{x:.0}\" y=\"{y:.0}\" width=\"12\" height=\"12\" rx=\"2\" fill=\"{}\"/>\n",
            LEVELS[cell.level as usize]
        ));
    }
    let (sx, sy) = center(route::start());
    svg.push_str(&format!(
        "<g class=\"mv\" transform=\"translate({sx:.2} {sy:.2})\"><g class=\"sp\">{}</g></g>\n</svg>\n",
        gear_svg(0.0, 0.0, GEAR_R)
    ));
    svg
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::WIDTH;

    #[test]
    fn gear_starts_and_ends_fully_outside_the_view() {
        for cols in [53, 54] {
            let grid = Grid::from_levels(&vec![[0u8; 7]; cols]);
            let (sx, _) = center(route::start());
            let (ex, _) = center(route::end(&grid));
            assert!(sx + GEAR_R < 0.0, "start visible: {sx}");
            assert!(ex - GEAR_R > WIDTH as f64, "end visible with {cols} cols: {ex}");
        }
    }

    #[test]
    fn grid_fits_inside_the_card() {
        let (x, _) = center(Pos { x: 53, y: 6 });
        let (_, y) = center(Pos { x: 0, y: 6 });
        assert!(x + CELL / 2.0 < WIDTH as f64);
        assert!(y + CELL / 2.0 < HEIGHT as f64);
    }

    #[test]
    fn turning_points_keep_only_corners() {
        let p = |x, y| Pos { x, y };
        let steps = [p(0, 0), p(1, 0), p(2, 0), p(2, 1), p(2, 2), p(3, 2)];
        assert_eq!(turning_points(&steps), vec![0, 2, 4, 5]);
    }

    #[test]
    fn every_ground_cell_gets_its_own_keyframes() {
        let grid = Grid::from_levels(&[[0, 1, 0, 0, 0, 0, 2], [0; 7], [4, 0, 0, 0, 0, 0, 0]]);
        let svg = render(&grid);
        assert_eq!(svg.matches("@keyframes k").count(), 3);
        assert_eq!(svg.matches("class=\"e\"").count(), 3);
        assert_eq!(svg.matches("<rect").count(), 1 + 21); // card + cells
        roxmltree::Document::parse(&svg).expect("well-formed XML");
    }

    #[test]
    fn full_year_stays_under_100kb() {
        let grid = Grid::from_levels(&[[4u8; 7]; 53]);
        let svg = render(&grid);
        assert!(svg.len() < 100_000, "gear.svg is {} bytes", svg.len());
    }

    #[test]
    fn month_labels_mark_the_first_of_each_month() {
        // from_levels starts on 2025-01-05, so 1 Feb 2025 is in column 3.
        let grid = Grid::from_levels(&[[0u8; 7]; 10]);
        let svg = render(&grid);
        assert!(svg.contains(">Feb</text>"));
        assert!(svg.contains("<text x=\"74\""));
    }
}
