//! GitHub GraphQL: the two queries, the HTTP client and the response parsing.
//! Parsing is separate from HTTP so it can be tested with saved responses.

use anyhow::{Context, Result, anyhow, bail};
use chrono::NaiveDate;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::json;

use crate::model::{Cell, Grid, Language};

pub const CALENDAR_QUERY: &str = "query($login: String!) { user(login: $login) { contributionsCollection { contributionCalendar { totalContributions weeks { contributionDays { date weekday contributionCount contributionLevel } } } } } }";

pub const LANGUAGES_QUERY: &str = "query($login: String!, $cursor: String) { user(login: $login) { repositories(first: 100, after: $cursor, ownerAffiliations: OWNER, isFork: false) { pageInfo { hasNextPage endCursor } nodes { languages(first: 20, orderBy: {field: SIZE, direction: DESC}) { edges { size node { name color } } } } } } }";

const ENDPOINT: &str = "https://api.github.com/graphql";

#[derive(Deserialize)]
struct Envelope<T> {
    data: Option<T>,
    errors: Option<Vec<GqlError>>,
}

#[derive(Deserialize)]
struct GqlError {
    message: String,
}

#[derive(Deserialize)]
struct UserData<U> {
    user: Option<U>,
}

/// Unwraps `{"data":{"user":...},"errors":[...]}`, turning GraphQL errors into `Err`.
fn user_from<U: DeserializeOwned>(json: &str, label: &str) -> Result<U> {
    let envelope: Envelope<UserData<U>> = serde_json::from_str(json)
        .with_context(|| format!("unexpected JSON in the {label} response"))?;
    if let Some(errors) = envelope.errors.filter(|e| !e.is_empty()) {
        let messages: Vec<String> = errors.into_iter().map(|e| e.message).collect();
        bail!("GitHub returned errors for the {label} query: {}", messages.join("; "));
    }
    envelope
        .data
        .and_then(|d| d.user)
        .ok_or_else(|| anyhow!("user not found in the {label} response"))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CalendarUser {
    contributions_collection: Collection,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Collection {
    contribution_calendar: Calendar,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Calendar {
    total_contributions: u32,
    weeks: Vec<Week>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Week {
    contribution_days: Vec<Day>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Day {
    date: NaiveDate,
    weekday: usize,
    contribution_count: u32,
    contribution_level: String,
}

fn level_of(name: &str) -> Result<u8> {
    Ok(match name {
        "NONE" => 0,
        "FIRST_QUARTILE" => 1,
        "SECOND_QUARTILE" => 2,
        "THIRD_QUARTILE" => 3,
        "FOURTH_QUARTILE" => 4,
        other => bail!("unknown contributionLevel {other}"),
    })
}

/// Parses the response of `CALENDAR_QUERY`.
pub fn parse_calendar(json: &str) -> Result<Grid> {
    let user: CalendarUser = user_from(json, "calendar")?;
    let calendar = user.contributions_collection.contribution_calendar;
    let mut cells = Vec::new();
    for (col, week) in calendar.weeks.iter().enumerate() {
        for day in &week.contribution_days {
            cells.push(Cell {
                col,
                row: day.weekday,
                date: day.date,
                count: day.contribution_count,
                level: level_of(&day.contribution_level)?,
            });
        }
    }
    cells.sort_by_key(|c| c.date);
    Ok(Grid { cols: calendar.weeks.len(), cells, total: calendar.total_contributions })
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct LanguagesUser {
    repositories: Repositories,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Repositories {
    page_info: PageInfo,
    nodes: Vec<Repo>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageInfo {
    has_next_page: bool,
    end_cursor: Option<String>,
}

#[derive(Deserialize)]
struct Repo {
    languages: Edges,
}

#[derive(Deserialize)]
struct Edges {
    edges: Vec<Edge>,
}

#[derive(Deserialize)]
struct Edge {
    size: u64,
    node: LanguageNode,
}

#[derive(Deserialize)]
struct LanguageNode {
    name: String,
    color: Option<String>,
}

/// Parses one page of `LANGUAGES_QUERY`: one `Language` per repo and language,
/// plus the cursor of the next page if there is one.
pub fn parse_languages_page(json: &str) -> Result<(Vec<Language>, Option<String>)> {
    let user: LanguagesUser = user_from(json, "languages")?;
    let languages = user
        .repositories
        .nodes
        .into_iter()
        .flat_map(|repo| repo.languages.edges)
        .map(|e| Language { name: e.node.name, color: e.node.color, bytes: e.size })
        .collect();
    let info = user.repositories.page_info;
    let next = if info.has_next_page { info.end_cursor } else { None };
    Ok((languages, next))
}

/// Thin HTTP client for the GitHub GraphQL API.
pub struct Client {
    token: String,
}

impl Client {
    pub fn new(token: String) -> Client {
        Client { token }
    }

    fn post(&self, label: &str, query: &str, variables: serde_json::Value) -> Result<String> {
        let body = json!({ "query": query, "variables": variables });
        let mut response = ureq::post(ENDPOINT)
            .header("Authorization", &format!("Bearer {}", self.token))
            .header("User-Agent", "rustgear")
            .send_json(&body)
            .with_context(|| format!("GitHub {label} query failed"))?;
        response
            .body_mut()
            .read_to_string()
            .with_context(|| format!("cannot read the GitHub {label} response"))
    }

    pub fn calendar(&self, login: &str) -> Result<Grid> {
        let json = self.post("calendar", CALENDAR_QUERY, json!({ "login": login }))?;
        parse_calendar(&json)
    }

    pub fn languages(&self, login: &str) -> Result<Vec<Language>> {
        let mut all = Vec::new();
        let mut cursor: Option<String> = None;
        loop {
            let variables = json!({ "login": login, "cursor": cursor });
            let json = self.post("languages", LANGUAGES_QUERY, variables)?;
            let (page, next) = parse_languages_page(&json)?;
            all.extend(page);
            match next {
                Some(c) => cursor = Some(c),
                None => return Ok(all),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CALENDAR: &str = r#"{"data":{"user":{"contributionsCollection":{"contributionCalendar":{
        "totalContributions":7,
        "weeks":[
          {"contributionDays":[
            {"date":"2025-12-06","weekday":6,"contributionCount":0,"contributionLevel":"NONE"}]},
          {"contributionDays":[
            {"date":"2025-12-07","weekday":0,"contributionCount":3,"contributionLevel":"SECOND_QUARTILE"},
            {"date":"2025-12-08","weekday":1,"contributionCount":4,"contributionLevel":"FOURTH_QUARTILE"}]}
        ]}}}}}"#;

    #[test]
    fn parses_calendar_into_cells() {
        let grid = parse_calendar(CALENDAR).unwrap();
        assert_eq!(grid.cols, 2);
        assert_eq!(grid.total, 7);
        assert_eq!(grid.cells.len(), 3);
        let c = &grid.cells[2];
        assert_eq!((c.col, c.row, c.count, c.level), (1, 1, 4, 4));
        assert_eq!(c.date, NaiveDate::from_ymd_opt(2025, 12, 8).unwrap());
        assert_eq!(grid.cells[1].level, 2);
    }

    #[test]
    fn maps_every_contribution_level() {
        let names = ["NONE", "FIRST_QUARTILE", "SECOND_QUARTILE", "THIRD_QUARTILE", "FOURTH_QUARTILE"];
        let levels: Vec<u8> = names.iter().map(|n| level_of(n).unwrap()).collect();
        assert_eq!(levels, vec![0, 1, 2, 3, 4]);
        assert!(level_of("FIFTH").is_err());
    }

    #[test]
    fn graphql_errors_become_an_error() {
        let json = r#"{"data":{"user":null},"errors":[{"message":"Could not resolve to a User"}]}"#;
        let err = format!("{:#}", parse_calendar(json).unwrap_err());
        assert!(err.contains("Could not resolve to a User"), "error was: {err}");
    }

    #[test]
    fn missing_user_is_an_error() {
        let err = format!("{:#}", parse_calendar(r#"{"data":{"user":null}}"#).unwrap_err());
        assert!(err.contains("user not found"), "error was: {err}");
    }

    #[test]
    fn parses_a_languages_page_with_cursor() {
        let json = r##"{"data":{"user":{"repositories":{
            "pageInfo":{"hasNextPage":true,"endCursor":"abc"},
            "nodes":[
              {"languages":{"edges":[{"size":100,"node":{"name":"Rust","color":"#dea584"}}]}},
              {"languages":{"edges":[{"size":40,"node":{"name":"HCL","color":null}}]}}
            ]}}}}"##;
        let (langs, next) = parse_languages_page(json).unwrap();
        assert_eq!(next.as_deref(), Some("abc"));
        assert_eq!(
            langs,
            vec![
                Language { name: "Rust".into(), color: Some("#dea584".into()), bytes: 100 },
                Language { name: "HCL".into(), color: None, bytes: 40 },
            ]
        );
    }

    #[test]
    fn last_languages_page_has_no_cursor() {
        let json = r#"{"data":{"user":{"repositories":{
            "pageInfo":{"hasNextPage":false,"endCursor":"zzz"},"nodes":[]}}}}"#;
        let (langs, next) = parse_languages_page(json).unwrap();
        assert!(langs.is_empty());
        assert_eq!(next, None);
    }
}
