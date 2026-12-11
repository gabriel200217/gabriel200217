//! header.svg: spinning gear, name, and a terminal that types the tagline once.
//! Typing reveals one <tspan> per character, so it works with any font width.

use super::gear::gear_svg;
use super::{ACCENT, MONO, MUTED, SANS, TEXT, escape, open};
use crate::config::Profile;

pub const HEIGHT: u32 = 170;
pub const CMD_START_MS: u32 = 800;
pub const CMD_CHAR_MS: u32 = 60;
pub const GAP_MS: u32 = 400;
pub const TAG_CHAR_MS: u32 = 40;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Schedule {
    /// When the tagline (and its "> " prompt) starts typing.
    pub tagline_ms: u32,
    /// When the tagline is done and the cursor starts blinking.
    pub cursor_ms: u32,
}

pub fn schedule(profile: &Profile) -> Schedule {
    let cmd = profile.command.chars().count() as u32;
    let tag = profile.tagline.chars().count() as u32;
    let tagline_ms = CMD_START_MS + cmd * CMD_CHAR_MS + GAP_MS;
    Schedule { tagline_ms, cursor_ms: tagline_ms + tag * TAG_CHAR_MS }
}

/// One <tspan> per character, the i-th revealed at `start_ms + i * per_ms`.
pub fn typed(text: &str, start_ms: u32, per_ms: u32) -> String {
    text.chars()
        .enumerate()
        .map(|(i, ch)| {
            format!(
                "<tspan class=\"k\" style=\"animation-delay:{}ms\">{}</tspan>",
                start_ms + i as u32 * per_ms,
                escape(&ch.to_string())
            )
        })
        .collect()
}

pub fn render(profile: &Profile) -> String {
    let css = ".k{animation:show 1ms both}\
               .nm{animation:show 600ms ease-out both}\
               .cur{animation:blink 1000ms steps(1) infinite both}\
               .hg{animation:sp 8000ms linear infinite;transform-box:fill-box;transform-origin:50% 50%}\
               @keyframes show{from{opacity:0}to{opacity:1}}\
               @keyframes blink{0%{opacity:0}50%{opacity:1}}\
               @keyframes sp{to{transform:rotate(360deg)}}";
    let s = schedule(profile);
    let label = format!("{} — {}", profile.name, profile.tagline);
    let pre = "xml:space=\"preserve\" style=\"white-space:pre\"";

    let mut svg = open(HEIGHT, &label, css);
    svg.push_str(&format!("<g class=\"hg\">{}</g>\n", gear_svg(90.0, 85.0, 45.0)));
    svg.push_str(&format!(
        "<text class=\"nm\" x=\"170\" y=\"62\" fill=\"{TEXT}\" font-family=\"{SANS}\" font-size=\"34\" font-weight=\"700\">{}</text>\n",
        escape(&profile.name)
    ));
    svg.push_str(&format!(
        "<text x=\"170\" y=\"100\" fill=\"{MUTED}\" font-family=\"{MONO}\" font-size=\"16\" {pre}><tspan fill=\"{ACCENT}\">$ </tspan>{}</text>\n",
        typed(&profile.command, CMD_START_MS, CMD_CHAR_MS)
    ));
    svg.push_str(&format!(
        "<text x=\"170\" y=\"128\" fill=\"{TEXT}\" font-family=\"{MONO}\" font-size=\"16\" {pre}><tspan class=\"k\" style=\"animation-delay:{t}ms\" fill=\"{ACCENT}\">&gt; </tspan>{typed}<tspan class=\"cur\" style=\"animation-delay:{c}ms\" fill=\"{ACCENT}\">▋</tspan></text>\n",
        t = s.tagline_ms,
        typed = typed(&profile.tagline, s.tagline_ms, TAG_CHAR_MS),
        c = s.cursor_ms,
    ));
    svg.push_str("</svg>\n");
    svg
}

#[cfg(test)]
mod tests {
    use super::*;

    fn profile(tagline: &str) -> Profile {
        Profile {
            user: "someone".into(),
            name: "Gabriel Chacon".into(),
            tagline: tagline.into(),
            command: "cargo run".into(),
            exclude_languages: vec![],
            top_languages: 5,
        }
    }

    #[test]
    fn typed_reveals_one_char_at_a_time() {
        assert_eq!(
            typed("a&", 100, 10),
            "<tspan class=\"k\" style=\"animation-delay:100ms\">a</tspan>\
             <tspan class=\"k\" style=\"animation-delay:110ms\">&amp;</tspan>"
        );
    }

    #[test]
    fn tagline_starts_after_the_command_and_cursor_after_the_tagline() {
        // "cargo run" = 9 chars: 800 + 9*60 + 400 = 1740; "abc" = 3 chars: 1740 + 3*40 = 1860
        assert_eq!(schedule(&profile("abc")), Schedule { tagline_ms: 1740, cursor_ms: 1860 });
    }

    #[test]
    fn renders_well_formed_svg_with_escaped_text() {
        let p = profile("APIs & CI/CD <3");
        let svg = render(&p);
        let doc = roxmltree::Document::parse(&svg).expect("well-formed XML");
        let text: String = doc.descendants().filter(|n| n.is_text()).map(|n| n.text().unwrap()).collect();
        assert!(text.contains("Gabriel Chacon"));
        assert!(text.contains("APIs & CI/CD <3"));
        let cursor = format!("animation-delay:{}ms\" fill=\"#f46623\">▋", schedule(&p).cursor_ms);
        assert!(svg.contains(&cursor));
    }
}
