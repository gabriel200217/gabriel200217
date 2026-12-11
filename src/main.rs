use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use rustgear::{config, github};

#[derive(Debug, PartialEq)]
struct Args {
    config: PathBuf,
    out: PathBuf,
    fixture: Option<PathBuf>,
}

const USAGE: &str = "usage: rustgear --config profile.toml --out dist [--fixture DIR]";

fn parse_args(mut args: impl Iterator<Item = String>) -> Result<Args> {
    let (mut config, mut out, mut fixture) = (None, None, None);
    while let Some(flag) = args.next() {
        let slot = match flag.as_str() {
            "--config" => &mut config,
            "--out" => &mut out,
            "--fixture" => &mut fixture,
            other => bail!("unknown argument {other}\n{USAGE}"),
        };
        let value = args.next().with_context(|| format!("{flag} needs a value\n{USAGE}"))?;
        *slot = Some(PathBuf::from(value));
    }
    Ok(Args {
        config: config.context(USAGE)?,
        out: out.context(USAGE)?,
        fixture,
    })
}

fn main() -> Result<()> {
    let args = parse_args(std::env::args().skip(1))?;
    let profile = config::load(&args.config)?;

    let (grid, langs) = match &args.fixture {
        Some(dir) => {
            let read = |name: &str| {
                let path = dir.join(name);
                fs::read_to_string(&path).with_context(|| format!("cannot read {}", path.display()))
            };
            let grid = github::parse_calendar(&read("calendar.json")?)?;
            let (langs, _) = github::parse_languages_page(&read("languages.json")?)?;
            (grid, langs)
        }
        None => {
            let token = std::env::var("GITHUB_TOKEN")
                .context("GITHUB_TOKEN is not set (or pass --fixture DIR to render offline)")?;
            let client = github::Client::new(token);
            (client.calendar(&profile.user)?, client.languages(&profile.user)?)
        }
    };

    let images = rustgear::render_all(&profile, &grid, &langs);
    fs::create_dir_all(&args.out).with_context(|| format!("cannot create {}", args.out.display()))?;
    for (name, svg) in [("gear.svg", &images.gear), ("header.svg", &images.header), ("stats.svg", &images.stats)] {
        let path = args.out.join(name);
        fs::write(&path, svg).with_context(|| format!("cannot write {}", path.display()))?;
        println!("wrote {} ({} bytes)", path.display(), svg.len());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(s: &str) -> Result<Args> {
        parse_args(s.split_whitespace().map(String::from))
    }

    #[test]
    fn parses_all_flags() {
        let a = args("--config p.toml --out dist --fixture fx").unwrap();
        assert_eq!(
            a,
            Args { config: "p.toml".into(), out: "dist".into(), fixture: Some("fx".into()) }
        );
    }

    #[test]
    fn fixture_is_optional() {
        assert_eq!(args("--out d --config c").unwrap().fixture, None);
    }

    #[test]
    fn rejects_missing_or_unknown_flags() {
        assert!(args("--config c").is_err());
        assert!(args("--config c --out d --verbose").is_err());
        assert!(args("--config").is_err());
    }
}
