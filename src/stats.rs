//! Numbers for the stats card: streaks, top languages, number formatting.

use std::collections::BTreeMap;

use crate::model::{Grid, Language};

/// Color used when GitHub has no color for a language.
pub const FALLBACK_COLOR: &str = "#8b8b8b";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Streaks {
    pub current: u32,
    pub longest: u32,
}

/// "Today" is the last day of the calendar. The current streak is not broken
/// until today ends: if today has no contributions it counts from yesterday.
pub fn streaks(grid: &Grid) -> Streaks {
    let counts: Vec<u32> = grid.cells.iter().map(|c| c.count).collect();
    let n = counts.len();
    let start = match n {
        0 => None,
        _ if counts[n - 1] > 0 => Some(n - 1),
        _ if n >= 2 && counts[n - 2] > 0 => Some(n - 2),
        _ => None,
    };
    let current = start.map_or(0, |s| counts[..=s].iter().rev().take_while(|&&c| c > 0).count() as u32);

    let mut longest = 0;
    let mut run = 0;
    for &c in &counts {
        run = if c > 0 { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    Streaks { current, longest }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LangShare {
    pub name: String,
    pub color: String,
    /// 0–100, relative to every language that is not excluded.
    pub percent: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LangSummary {
    /// The `top` biggest languages, biggest first.
    pub top: Vec<LangShare>,
    /// Percent of the rest; 0 when there is no rest.
    pub other: f64,
}

/// Sums bytes per language name across repos, drops `exclude` (case-insensitive)
/// and keeps the `top` biggest. Ties are broken by name, so output is deterministic.
pub fn top_languages(langs: &[Language], exclude: &[String], top: usize) -> LangSummary {
    let mut totals: BTreeMap<&str, (u64, Option<&str>)> = BTreeMap::new();
    for lang in langs {
        if exclude.iter().any(|e| e.eq_ignore_ascii_case(&lang.name)) {
            continue;
        }
        let entry = totals.entry(lang.name.as_str()).or_insert((0, None));
        entry.0 += lang.bytes;
        if entry.1.is_none() {
            entry.1 = lang.color.as_deref();
        }
    }
    let sum: u64 = totals.values().map(|(bytes, _)| bytes).sum();
    if sum == 0 {
        return LangSummary { top: Vec::new(), other: 0.0 };
    }
    let mut ranked: Vec<(&str, u64, Option<&str>)> =
        totals.into_iter().map(|(name, (bytes, color))| (name, bytes, color)).collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));

    let pct = |bytes: u64| bytes as f64 * 100.0 / sum as f64;
    let rest: u64 = ranked.iter().skip(top).map(|l| l.1).sum();
    let top = ranked
        .into_iter()
        .take(top)
        .map(|(name, bytes, color)| LangShare {
            name: name.to_string(),
            color: color.unwrap_or(FALLBACK_COLOR).to_string(),
            percent: pct(bytes),
        })
        .collect();
    LangSummary { top, other: pct(rest) }
}

/// 1234567 -> "1,234,567".
pub fn thousands(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// 1 -> "1 day", anything else -> "N days".
pub fn days(n: u32) -> String {
    if n == 1 { "1 day".to_string() } else { format!("{n} days") }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A grid whose days, in order, have the given counts (as levels).
    fn grid_of(counts: &[u8]) -> Grid {
        let mut columns = Vec::new();
        for chunk in counts.chunks(7) {
            let mut col = [0u8; 7];
            col[..chunk.len()].copy_from_slice(chunk);
            columns.push(col);
        }
        let mut grid = Grid::from_levels(&columns);
        grid.cells.truncate(counts.len());
        grid
    }

    #[test]
    fn current_streak_counts_back_from_today() {
        assert_eq!(streaks(&grid_of(&[1, 0, 1, 1, 1])).current, 3);
    }

    #[test]
    fn current_streak_survives_an_empty_today() {
        assert_eq!(streaks(&grid_of(&[1, 1, 0, 1, 1, 0])).current, 2);
    }

    #[test]
    fn current_streak_is_zero_when_today_and_yesterday_are_empty() {
        assert_eq!(streaks(&grid_of(&[1, 1, 1, 0, 0])).current, 0);
    }

    #[test]
    fn longest_streak_is_the_longest_run() {
        let s = streaks(&grid_of(&[1, 1, 0, 1, 1, 1, 1, 0, 1]));
        assert_eq!(s, Streaks { current: 1, longest: 4 });
    }

    #[test]
    fn empty_grid_has_no_streaks() {
        assert_eq!(streaks(&grid_of(&[])), Streaks { current: 0, longest: 0 });
    }

    fn lang(name: &str, color: Option<&str>, bytes: u64) -> Language {
        Language { name: name.into(), color: color.map(Into::into), bytes }
    }

    #[test]
    fn sums_per_language_and_excludes_case_insensitively() {
        let langs = [
            lang("Rust", Some("#dea584"), 300),
            lang("HTML", Some("#e34c26"), 9000),
            lang("Rust", Some("#dea584"), 300),
            lang("Python", Some("#3572A5"), 400),
        ];
        let s = top_languages(&langs, &["html".to_string()], 5);
        let names: Vec<&str> = s.top.iter().map(|l| l.name.as_str()).collect();
        assert_eq!(names, vec!["Rust", "Python"]);
        assert!((s.top[0].percent - 60.0).abs() < 1e-9);
        assert!((s.top[1].percent - 40.0).abs() < 1e-9);
        assert_eq!(s.other, 0.0);
    }

    #[test]
    fn rest_goes_to_other_and_missing_color_falls_back() {
        let langs = [lang("A", None, 50), lang("B", Some("#111111"), 30), lang("C", Some("#222222"), 20)];
        let s = top_languages(&langs, &[], 2);
        assert_eq!(s.top.len(), 2);
        assert_eq!(s.top[0].color, FALLBACK_COLOR);
        assert!((s.other - 20.0).abs() < 1e-9);
    }

    #[test]
    fn ties_are_broken_by_name() {
        let langs = [lang("Zig", None, 10), lang("Go", None, 10)];
        let s = top_languages(&langs, &[], 5);
        assert_eq!(s.top[0].name, "Go");
    }

    #[test]
    fn no_languages_gives_an_empty_summary() {
        let s = top_languages(&[lang("CSS", None, 10)], &["CSS".to_string()], 5);
        assert!(s.top.is_empty());
        assert_eq!(s.other, 0.0);
    }

    #[test]
    fn formats_thousands_and_days() {
        assert_eq!(thousands(0), "0");
        assert_eq!(thousands(999), "999");
        assert_eq!(thousands(1234), "1,234");
        assert_eq!(thousands(1234567), "1,234,567");
        assert_eq!(days(1), "1 day");
        assert_eq!(days(0), "0 days");
        assert_eq!(days(27), "27 days");
    }
}
