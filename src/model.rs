//! Plain data types shared by every module.

use chrono::{Days, NaiveDate};

/// One day of the contribution calendar.
#[derive(Debug, Clone, PartialEq)]
pub struct Cell {
    /// Week index, 0 = oldest week.
    pub col: usize,
    /// Weekday, 0 = Sunday.
    pub row: usize,
    pub date: NaiveDate,
    pub count: u32,
    /// 0 (no contributions) to 4 (top quartile).
    pub level: u8,
}

/// The whole contribution calendar, cells in chronological order.
#[derive(Debug, Clone, PartialEq)]
pub struct Grid {
    pub cols: usize,
    pub cells: Vec<Cell>,
    pub total: u32,
}

/// Bytes of one language in one repository.
#[derive(Debug, Clone, PartialEq)]
pub struct Language {
    pub name: String,
    pub color: Option<String>,
    pub bytes: u64,
}

/// A position on the grid; may lie outside it (the gear enters and leaves off-grid).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Pos {
    pub x: i32,
    pub y: i32,
}

impl Cell {
    pub fn pos(&self) -> Pos {
        Pos { x: self.col as i32, y: self.row as i32 }
    }
}

impl Grid {
    /// Builds a grid from columns of 7 levels (Sunday first), starting on Sunday 2025-01-05.
    /// Each cell's count equals its level. Meant for tests and examples.
    pub fn from_levels(columns: &[[u8; 7]]) -> Grid {
        let start = NaiveDate::from_ymd_opt(2025, 1, 5).expect("valid date");
        let mut cells = Vec::new();
        for (col, days) in columns.iter().enumerate() {
            for (row, &level) in days.iter().enumerate() {
                let offset = (col * 7 + row) as u64;
                cells.push(Cell {
                    col,
                    row,
                    date: start + Days::new(offset),
                    count: u32::from(level),
                    level,
                });
            }
        }
        let total = cells.iter().map(|c| c.count).sum();
        Grid { cols: columns.len(), cells, total }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_levels_lays_out_columns_of_seven_days() {
        let grid = Grid::from_levels(&[[0, 1, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0, 4]]);
        assert_eq!(grid.cols, 2);
        assert_eq!(grid.cells.len(), 14);
        assert_eq!(grid.total, 5);
        let last = &grid.cells[13];
        assert_eq!((last.col, last.row, last.level), (1, 6, 4));
        assert_eq!(last.date, NaiveDate::from_ymd_opt(2025, 1, 18).unwrap());
        assert_eq!(grid.cells[1].pos(), Pos { x: 0, y: 1 });
    }
}
