//! Shared palette and SVG helpers. Every image is a dark card 850 px wide.

pub mod gear;
pub mod grid;
pub mod header;
pub mod stats;

pub const WIDTH: u32 = 850;

pub const BG: &str = "#14110f";
pub const BORDER: &str = "#2a2420";
pub const EMPTY: &str = "#221c19";
/// Index = contribution level; 0 is the empty color.
pub const LEVELS: [&str; 5] = [EMPTY, "#4a2412", "#7c3415", "#b8461b", "#f46623"];
pub const FLASH: &str = "#ffd2a8";
pub const TEXT: &str = "#f2e8e1";
pub const MUTED: &str = "#a8998f";
pub const ACCENT: &str = "#f46623";
pub const GEAR_BODY: &str = "#d8d2cc";
pub const GEAR_EDGE: &str = "#8a817a";
pub const GEAR_HUB: &str = "#f46623";
pub const OTHER: &str = "#3a322d";

pub const SANS: &str = "-apple-system,'Segoe UI',Helvetica,Arial,sans-serif";
pub const MONO: &str = "ui-monospace,SFMono-Regular,Consolas,Menlo,monospace";

/// Turns every animation off for people who ask for less motion.
pub const REDUCED_MOTION: &str =
    "@media (prefers-reduced-motion:reduce){*{animation:none!important}}";

/// Escapes text for use inside XML elements and attributes.
pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

/// Opens an SVG of `WIDTH` x `height` with its stylesheet and the card background.
/// Close it with `</svg>`.
pub fn open(height: u32, label: &str, css: &str) -> String {
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" role=\"img\" aria-label=\"{label}\">\n\
         <style>{css}{REDUCED_MOTION}</style>\n\
         <rect x=\"0.5\" y=\"0.5\" width=\"{iw}\" height=\"{ih}\" rx=\"10\" fill=\"{BG}\" stroke=\"{BORDER}\"/>\n",
        w = WIDTH,
        h = height,
        iw = WIDTH - 1,
        ih = height - 1,
        label = escape(label),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_xml_special_characters() {
        assert_eq!(escape("A & B <C> \"d\" 'e' ·"), "A &amp; B &lt;C&gt; &quot;d&quot; &apos;e&apos; ·");
    }

    #[test]
    fn open_draws_the_card() {
        let svg = open(150, "a & b", ".x{}");
        assert!(svg.starts_with("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"850\" height=\"150\""));
        assert!(svg.contains("aria-label=\"a &amp; b\""));
        assert!(svg.contains("<style>.x{}@media (prefers-reduced-motion:reduce)"));
        assert!(svg.contains("width=\"849\" height=\"149\" rx=\"10\" fill=\"#14110f\""));
    }
}
