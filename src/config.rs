//! `profile.toml`: the texts and settings that can change without touching code.

use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub user: String,
    pub name: String,
    pub tagline: String,
    pub command: String,
    pub exclude_languages: Vec<String>,
    pub top_languages: usize,
}

pub fn parse(text: &str) -> Result<Profile> {
    toml::from_str(text).context("invalid profile.toml")
}

pub fn load(path: &Path) -> Result<Profile> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("cannot read {}", path.display()))?;
    parse(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"
user = "gabriel200217"
name = "Gabriel Chacon"
tagline = "Backend & DevOps · APIs, CI/CD & Rust"
command = "cargo run --release"
exclude_languages = ["HTML", "CSS"]
top_languages = 5
"#;

    #[test]
    fn parses_the_sample_profile() {
        let p = parse(SAMPLE).unwrap();
        assert_eq!(p.user, "gabriel200217");
        assert_eq!(p.name, "Gabriel Chacon");
        assert_eq!(p.tagline, "Backend & DevOps · APIs, CI/CD & Rust");
        assert_eq!(p.exclude_languages, vec!["HTML", "CSS"]);
        assert_eq!(p.top_languages, 5);
    }

    #[test]
    fn missing_field_is_named_in_the_error() {
        let text = SAMPLE.replace("tagline = \"Backend & DevOps · APIs, CI/CD & Rust\"\n", "");
        let err = format!("{:#}", parse(&text).unwrap_err());
        assert!(err.contains("tagline"), "error was: {err}");
    }
}
