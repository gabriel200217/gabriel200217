//! The gear: an original 12-tooth cog (not the Rust logo), drawn at any size.

use std::f64::consts::{FRAC_PI_2, TAU};

use super::{GEAR_BODY, GEAR_EDGE, GEAR_HUB};

pub const TEETH: usize = 12;
/// Root (valley) radius as a fraction of the outer radius.
pub const ROOT: f64 = 0.79;
/// Hub radius as a fraction of the outer radius.
pub const HUB: f64 = 0.3;

fn polar(cx: f64, cy: f64, r: f64, angle: f64) -> (f64, f64) {
    (cx + r * angle.cos(), cy + r * angle.sin())
}

/// The 4 corners of every tooth, clockwise from the top tooth:
/// root, tip, tip, root. 48 points in all.
pub fn gear_points(cx: f64, cy: f64, r: f64) -> Vec<(f64, f64)> {
    let pitch = TAU / TEETH as f64;
    let root = r * ROOT;
    let mut points = Vec::with_capacity(TEETH * 4);
    for i in 0..TEETH {
        let mid = -FRAC_PI_2 + i as f64 * pitch;
        points.push(polar(cx, cy, root, mid - 0.25 * pitch));
        points.push(polar(cx, cy, r, mid - 0.14 * pitch));
        points.push(polar(cx, cy, r, mid + 0.14 * pitch));
        points.push(polar(cx, cy, root, mid + 0.25 * pitch));
    }
    points
}

/// Outline as an SVG path: straight tooth flanks, root arcs between teeth.
pub fn gear_path(cx: f64, cy: f64, r: f64) -> String {
    let p = gear_points(cx, cy, r);
    let root = r * ROOT;
    let mut d = format!("M{:.2} {:.2}", p[0].0, p[0].1);
    for tooth in 0..TEETH {
        for k in 1..4 {
            let (x, y) = p[tooth * 4 + k];
            d.push_str(&format!("L{x:.2} {y:.2}"));
        }
        let (x, y) = p[((tooth + 1) % TEETH) * 4];
        d.push_str(&format!("A{root:.2} {root:.2} 0 0 1 {x:.2} {y:.2}"));
    }
    d.push('Z');
    d
}

/// The whole gear (body + hub) as SVG elements.
pub fn gear_svg(cx: f64, cy: f64, r: f64) -> String {
    format!(
        "<path d=\"{d}\" fill=\"{GEAR_BODY}\" stroke=\"{GEAR_EDGE}\" stroke-width=\"{sw:.2}\"/><circle cx=\"{cx:.2}\" cy=\"{cy:.2}\" r=\"{hr:.2}\" fill=\"{GEAR_HUB}\"/>",
        d = gear_path(cx, cy, r),
        sw = r * 0.06,
        hr = r * HUB,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dist(p: (f64, f64), c: (f64, f64)) -> f64 {
        ((p.0 - c.0).powi(2) + (p.1 - c.1).powi(2)).sqrt()
    }

    #[test]
    fn has_four_points_per_tooth_between_root_and_outer_radius() {
        let pts = gear_points(10.0, 20.0, 12.0);
        assert_eq!(pts.len(), 48);
        let d: Vec<f64> = pts.iter().map(|&p| dist(p, (10.0, 20.0))).collect();
        let max = d.iter().cloned().fold(f64::MIN, f64::max);
        let min = d.iter().cloned().fold(f64::MAX, f64::min);
        assert!((max - 12.0).abs() < 1e-9);
        assert!((min - 12.0 * ROOT).abs() < 1e-9);
    }

    #[test]
    fn first_tooth_points_up() {
        let pts = gear_points(0.0, 0.0, 10.0);
        // tips of tooth 0 sit above the center, symmetric around x = 0
        assert!(pts[1].1 < -9.0 && pts[2].1 < -9.0);
        assert!((pts[1].0 + pts[2].0).abs() < 1e-9);
    }

    #[test]
    fn path_is_closed_with_one_arc_per_tooth() {
        let d = gear_path(0.0, 0.0, 12.0);
        assert!(d.starts_with('M'));
        assert!(d.ends_with('Z'));
        assert_eq!(d.matches('A').count(), TEETH);
    }

    #[test]
    fn svg_has_body_and_hub() {
        let svg = gear_svg(5.0, 5.0, 10.0);
        assert!(svg.contains("fill=\"#d8d2cc\""));
        assert!(svg.contains("r=\"3.00\" fill=\"#f46623\""));
    }
}
