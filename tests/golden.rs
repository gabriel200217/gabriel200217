//! Renders the three SVGs from the saved fixtures and compares them with
//! tests/golden/*.svg. After an intended visual change, regenerate with
//! `UPDATE_GOLDEN=1 cargo test` and review the new files in a browser.

use std::fs;
use std::path::Path;

#[test]
fn svgs_match_golden_files() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let read = |p: &str| fs::read_to_string(root.join(p)).unwrap_or_else(|e| panic!("{p}: {e}"));

    let profile = rustgear::config::parse(&read("tests/fixtures/profile.toml")).unwrap();
    let grid = rustgear::github::parse_calendar(&read("tests/fixtures/calendar.json")).unwrap();
    let (langs, _) = rustgear::github::parse_languages_page(&read("tests/fixtures/languages.json")).unwrap();
    let images = rustgear::render_all(&profile, &grid, &langs);

    let update = std::env::var_os("UPDATE_GOLDEN").is_some();
    for (name, svg) in [("gear", &images.gear), ("header", &images.header), ("stats", &images.stats)] {
        roxmltree::Document::parse(svg).unwrap_or_else(|e| panic!("{name}.svg is not valid XML: {e}"));
        let path = root.join(format!("tests/golden/{name}.svg"));
        if update {
            fs::write(&path, svg).unwrap();
            continue;
        }
        let expected = fs::read_to_string(&path)
            .unwrap_or_else(|_| panic!("missing {}; run UPDATE_GOLDEN=1 cargo test", path.display()));
        assert!(*svg == expected, "{name}.svg changed; if intended run UPDATE_GOLDEN=1 cargo test and review it");
    }
}
