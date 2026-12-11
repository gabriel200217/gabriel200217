//! stats.svg: contributions, streaks and a stacked bar of top languages.

use super::{MUTED, OTHER, SANS, TEXT, escape, open};
use crate::stats::{LangSummary, Streaks, days, thousands};

pub const HEIGHT: u32 = 200;
pub const LABEL: &str = "GitHub stats: contributions, streaks and top languages";
pub const BAR_X: f64 = 40.0;
pub const BAR_Y: f64 = 130.0;
pub const BAR_W: f64 = 770.0;
pub const BAR_H: f64 = 10.0;
pub const LEGEND_Y: f64 = 165.0;
pub const LINE_H: f64 = 20.0;
pub const MAX_LINES: usize = 2;
/// Generous width estimate of one 12 px character; fonts are not known in advance.
pub const CHAR_W: f64 = 7.0;
/// Dot + space before the text of a legend item.
pub const DOT_W: f64 = 12.0;
pub const ITEM_GAP: f64 = 18.0;

/// Positions (x, baseline y) for as many legend items as fit in `MAX_LINES`
/// lines inside the bar's width; the rest are dropped.
pub fn layout_legend(labels: &[String]) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    let (mut x, mut line) = (BAR_X, 0);
    for label in labels {
        let w = DOT_W + label.chars().count() as f64 * CHAR_W;
        if x > BAR_X && x + w > BAR_X + BAR_W {
            line += 1;
            x = BAR_X;
        }
        if line >= MAX_LINES {
            break;
        }
        out.push((x, LEGEND_Y + line as f64 * LINE_H));
        x += w + ITEM_GAP;
    }
    out
}

pub fn render(total: u32, streaks: Streaks, langs: &LangSummary) -> String {
    let css = ".fd{animation:show 600ms ease-out both}@keyframes show{from{opacity:0}to{opacity:1}}";
    let mut svg = open(HEIGHT, LABEL, css);
    svg.push_str("<g class=\"fd\">\n");

    let figures = [
        (thousands(total), "contributions in the last year"),
        (days(streaks.current), "current streak"),
        (days(streaks.longest), "longest streak"),
    ];
    for ((value, label), x) in figures.iter().zip([40, 320, 600]) {
        svg.push_str(&format!(
            "<text x=\"{x}\" y=\"70\" fill=\"{TEXT}\" font-family=\"{SANS}\" font-size=\"30\" font-weight=\"700\">{value}</text>\n\
             <text x=\"{x}\" y=\"92\" fill=\"{MUTED}\" font-family=\"{SANS}\" font-size=\"12\">{label}</text>\n"
        ));
    }

    if langs.top.is_empty() {
        svg.push_str(&format!(
            "<text x=\"{BAR_X}\" y=\"140\" fill=\"{MUTED}\" font-family=\"{SANS}\" font-size=\"13\">No public code yet</text>\n"
        ));
    } else {
        let mut segments: Vec<(String, String, f64)> =
            langs.top.iter().map(|l| (l.name.clone(), l.color.clone(), l.percent)).collect();
        if langs.other > 0.0 {
            segments.push(("Other".to_string(), OTHER.to_string(), langs.other));
        }

        svg.push_str(&format!(
            "<clipPath id=\"bar\"><rect x=\"{BAR_X}\" y=\"{BAR_Y}\" width=\"{BAR_W}\" height=\"{BAR_H}\" rx=\"5\"/></clipPath>\n<g clip-path=\"url(#bar)\">"
        ));
        let mut x = BAR_X;
        for (_, color, percent) in &segments {
            let w = percent / 100.0 * BAR_W;
            svg.push_str(&format!(
                "<rect x=\"{x:.2}\" y=\"{BAR_Y}\" width=\"{w:.2}\" height=\"{BAR_H}\" fill=\"{color}\"/>"
            ));
            x += w;
        }
        svg.push_str("</g>\n");

        let labels: Vec<String> =
            segments.iter().map(|(name, _, percent)| format!("{name} {percent:.1}%")).collect();
        for ((x, y), (name, color, percent)) in layout_legend(&labels).into_iter().zip(&segments) {
            svg.push_str(&format!(
                "<circle cx=\"{cx:.0}\" cy=\"{cy:.0}\" r=\"4\" fill=\"{color}\"/><text x=\"{tx:.0}\" y=\"{y:.0}\" fill=\"{TEXT}\" font-family=\"{SANS}\" font-size=\"12\">{name} <tspan fill=\"{MUTED}\">{percent:.1}%</tspan></text>\n",
                cx = x + 4.0,
                cy = y - 4.0,
                tx = x + DOT_W,
                name = escape(name),
            ));
        }
    }

    svg.push_str("</g>\n</svg>\n");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stats::LangShare;

    fn share(name: &str, percent: f64) -> LangShare {
        LangShare { name: name.into(), color: "#dea584".into(), percent }
    }

    #[test]
    fn legend_fits_on_one_line_when_short() {
        let labels: Vec<String> = ["Rust 50.0%", "Go 50.0%"].iter().map(|s| s.to_string()).collect();
        let pos = layout_legend(&labels);
        assert_eq!(pos, vec![(40.0, 165.0), (40.0 + 12.0 + 70.0 + 18.0, 165.0)]);
    }

    #[test]
    fn legend_wraps_and_drops_what_does_not_fit() {
        let labels: Vec<String> = (0..20).map(|i| format!("Language number {i} 5.0%")).collect();
        let pos = layout_legend(&labels);
        assert!(pos.len() < 20);
        assert!(pos.iter().all(|&(_, y)| y == 165.0 || y == 185.0));
        assert!(pos.iter().any(|&(_, y)| y == 185.0));
    }

    #[test]
    fn renders_figures_bar_and_legend() {
        let langs = LangSummary { top: vec![share("Rust", 60.0), share("C++", 30.0)], other: 10.0 };
        let svg = render(1234, Streaks { current: 1, longest: 27 }, &langs);
        roxmltree::Document::parse(&svg).expect("well-formed XML");
        assert!(svg.contains(">1,234</text>"));
        assert!(svg.contains(">1 day</text>"));
        assert!(svg.contains(">27 days</text>"));
        assert!(svg.contains("width=\"462.00\" height=\"10\" fill=\"#dea584\""));
        assert!(svg.contains("fill=\"#3a322d\"")); // Other segment
        assert!(svg.contains(">C++ <tspan"));
        assert!(svg.contains("60.0%</tspan>"));
    }

    #[test]
    fn says_so_when_there_are_no_languages() {
        let langs = LangSummary { top: vec![], other: 0.0 };
        let svg = render(0, Streaks { current: 0, longest: 0 }, &langs);
        assert!(svg.contains("No public code yet"));
        assert!(!svg.contains("clipPath"));
    }
}
