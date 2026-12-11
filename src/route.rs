//! The gear's path: enter from the left, grind every cell with contributions,
//! leave on the right. Pure and deterministic.

use std::collections::HashMap;

use crate::model::{Grid, Pos};

/// Row the gear enters and leaves on.
pub const ENTRY_ROW: i32 = 3;

#[derive(Debug, Clone, PartialEq)]
pub struct Route {
    /// Every position, one unit step apart; `steps[0]` is the start.
    pub steps: Vec<Pos>,
    /// `(index into grid.cells, index into steps)` for each ground cell.
    pub eaten: Vec<(usize, usize)>,
}

pub fn start() -> Pos {
    Pos { x: -4, y: ENTRY_ROW }
}

pub fn end(grid: &Grid) -> Pos {
    Pos { x: grid.cols as i32 + 3, y: ENTRY_ROW }
}

fn manhattan(a: Pos, b: Pos) -> i32 {
    (a.x - b.x).abs() + (a.y - b.y).abs()
}

struct Walker {
    route: Route,
    pos: Pos,
    pending: HashMap<Pos, usize>,
}

impl Walker {
    fn step(&mut self, next: Pos) {
        self.pos = next;
        self.route.steps.push(next);
        if let Some(cell) = self.pending.remove(&next) {
            self.route.eaten.push((cell, self.route.steps.len() - 1));
        }
    }

    fn walk_x(&mut self, x: i32) {
        while self.pos.x != x {
            let dx = (x - self.pos.x).signum();
            self.step(Pos { x: self.pos.x + dx, y: self.pos.y });
        }
    }

    fn walk_y(&mut self, y: i32) {
        while self.pos.y != y {
            let dy = (y - self.pos.y).signum();
            self.step(Pos { x: self.pos.x, y: self.pos.y + dy });
        }
    }
}

/// Greedy nearest-neighbour: always head for the closest pending cell
/// (Manhattan distance, ties by column then row), horizontal first.
/// Any pending cell crossed on the way is ground too.
pub fn plan(grid: &Grid) -> Route {
    let pending = grid
        .cells
        .iter()
        .enumerate()
        .filter(|(_, c)| c.level > 0)
        .map(|(i, c)| (c.pos(), i))
        .collect();
    let mut w = Walker {
        route: Route { steps: vec![start()], eaten: Vec::new() },
        pos: start(),
        pending,
    };
    while let Some(target) = w
        .pending
        .keys()
        .copied()
        .min_by_key(|p| (manhattan(w.pos, *p), p.x, p.y))
    {
        w.walk_x(target.x);
        w.walk_y(target.y);
    }
    let exit = end(grid);
    w.walk_y(exit.y);
    w.walk_x(exit.x);
    w.route
}

#[cfg(test)]
mod tests {
    use super::*;

    const EMPTY: [u8; 7] = [0; 7];

    fn sample() -> Grid {
        Grid::from_levels(&[
            [0, 1, 0, 0, 0, 0, 2],
            EMPTY,
            [0, 0, 0, 3, 0, 0, 0],
            [4, 0, 0, 0, 0, 1, 0],
        ])
    }

    #[test]
    fn starts_and_ends_off_grid_on_the_entry_row() {
        let grid = sample();
        let r = plan(&grid);
        assert_eq!(r.steps.first(), Some(&Pos { x: -4, y: 3 }));
        assert_eq!(r.steps.last(), Some(&Pos { x: 7, y: 3 }));
    }

    #[test]
    fn every_step_moves_exactly_one_cell() {
        let r = plan(&sample());
        for pair in r.steps.windows(2) {
            assert_eq!(manhattan(pair[0], pair[1]), 1, "jump between {:?}", pair);
        }
    }

    #[test]
    fn grinds_every_cell_with_contributions_exactly_once() {
        let grid = sample();
        let r = plan(&grid);
        let mut eaten: Vec<usize> = r.eaten.iter().map(|&(cell, _)| cell).collect();
        eaten.sort();
        let expected: Vec<usize> =
            grid.cells.iter().enumerate().filter(|(_, c)| c.level > 0).map(|(i, _)| i).collect();
        assert_eq!(eaten, expected);
        for &(cell, step) in &r.eaten {
            assert_eq!(r.steps[step], grid.cells[cell].pos());
        }
    }

    #[test]
    fn eaten_steps_are_in_order() {
        let r = plan(&sample());
        assert!(r.eaten.windows(2).all(|w| w[0].1 < w[1].1));
    }

    #[test]
    fn is_deterministic() {
        assert_eq!(plan(&sample()), plan(&sample()));
    }

    #[test]
    fn empty_grid_is_a_straight_line() {
        let grid = Grid::from_levels(&[EMPTY, EMPTY, EMPTY]);
        let r = plan(&grid);
        assert!(r.eaten.is_empty());
        assert_eq!(r.steps.len(), 11); // from x = -4 to x = 6
        assert!(r.steps.iter().all(|p| p.y == ENTRY_ROW));
    }

    #[test]
    fn full_grid_is_fully_ground() {
        let grid = Grid::from_levels(&[[1; 7]; 53]);
        let r = plan(&grid);
        assert_eq!(r.eaten.len(), 371);
    }

    #[test]
    fn picks_the_nearest_cell_first_with_column_then_row_tiebreak() {
        // From (-4,3): (0,1) and (0,5) are both at distance 6; (0,1) wins on row.
        let grid = Grid::from_levels(&[[0, 1, 0, 0, 0, 1, 0]]);
        let r = plan(&grid);
        let first = r.eaten[0].0;
        assert_eq!(grid.cells[first].pos(), Pos { x: 0, y: 1 });
    }
}
