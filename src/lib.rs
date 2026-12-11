//! rustgear: draws the animated SVGs of a GitHub profile.

pub mod config;
pub mod github;
pub mod model;
pub mod render;
pub mod route;
pub mod stats;
pub mod timeline;

use config::Profile;
use model::{Grid, Language};

/// The three images, rendered in memory before anything is written to disk.
pub struct Images {
    pub gear: String,
    pub header: String,
    pub stats: String,
}

pub fn render_all(profile: &Profile, grid: &Grid, langs: &[Language]) -> Images {
    let summary = stats::top_languages(langs, &profile.exclude_languages, profile.top_languages);
    Images {
        gear: render::grid::render(grid),
        header: render::header::render(profile),
        stats: render::stats::render(grid.total, stats::streaks(grid), &summary),
    }
}
