//! Rule 47 on one answer: an empty answer says what was searched, never what exists.
use regex::Regex;

use super::{completeness_line_details, stdout_json, DoneAnswer};
use crate::done::RuleVerdict;

/// Words that say what exists rather than what the search found (SPEC-codegraph-server rule 47: never that a symbol
/// has no callers, is unused or is dead; orphans' entries are symbols with no callers found, never orphaned).
const CLAIMS: &str = r"(?i)\b(has no callers|have no callers|no callers exist|unused|dead|orphaned)\b";
/// Words that say what a search found.
const SEARCHED: &str = r"(?i)\bfound\b";
/// Quoted names and suggestions, which are entries' names and not the answer's own words.
const QUOTED: &str = r#""[^"]*"|`[^`]*`| — did you mean: .*$"#;
/// The heading orphans gives its entries (rule 47).
const ORPHANS_HEADING: &str = "symbols with no callers found";

/// Rule 47's verdict on a text (not JSON, not `--quiet`) answer that has no entries (an `<tool>/absent.*` id, asked about a name the corpus
/// does not hold) and on every orphans text answer; None for the rest. Only the answer's own prose is read: lines
/// not indented (entries and evidence are), not the completeness, `Stale:` or `Index:` lines, with quoted names and
/// suggestions cut out, so an entry named `unusedFoo` is no claim. The prose must make no claim of what exists, must
/// say what was searched (a line saying what was `found`; orphans: its `symbols with no callers found` heading), and
/// that line must come before the completeness line.
pub fn judge_empty_answer(answer: &DoneAnswer) -> Option<RuleVerdict> {
    let orphans = answer.tool == "orphans";
    let looks = (answer.id.contains("/absent.") || orphans) && !answer.quiet;
    if !looks || stdout_json(answer).is_some() {
        return None;
    }
    let (claims, searched, quoted) = (Regex::new(CLAIMS).ok()?, Regex::new(SEARCHED).ok()?, Regex::new(QUOTED).ok()?);
    let is_end = |line: &str| {
        completeness_line_details(line).is_some() || line.starts_with("Stale: ") || line.starts_with("Index: ")
    };
    let prose: Vec<(usize, String)> = (answer.stdout.iter().enumerate())
        .filter(|(_, line)| !line.starts_with(char::is_whitespace) && !is_end(line))
        .map(|(index, line)| (index, quoted.replace_all(line, "").into_owned()))
        .collect();
    let says_searched = |line: &str| if orphans { line.starts_with(ORPHANS_HEADING) } else { searched.is_match(line) };
    let end = answer.stdout.iter().position(|line| completeness_line_details(line).is_some());
    let (failure, line) = if let Some((index, words)) = prose.iter().find(|(_, words)| claims.is_match(words)) {
        (Some(format!("`{words}` says what exists")), Some(index + 1))
    } else {
        match prose.iter().find(|(_, words)| says_searched(words)) {
            None => (Some("no line says what was searched".into()), None),
            Some((index, _)) if end.is_some_and(|at| at < *index) => {
                (Some("the completeness line comes before what was searched".into()), Some(index + 1))
            }
            Some((index, _)) => (None, Some(index + 1)),
        }
    };
    Some(RuleVerdict { rule: 47, answer: answer.id.clone(), line, failure, owner: empty_owner(answer).to_string() })
}

/// Where the answer's words for what it searched are written.
fn empty_owner(answer: &DoneAnswer) -> &'static str {
    match (answer.tool.as_str(), answer.cli) {
        ("orphans", _) => "tools crates/tool-orphans/src/render/text_report.rs:18",
        ("affected", _) => "server crates/cli-nav/src/explore_commands/affected/print_affected.rs:123",
        (_, true) => "server crates/cli-nav/src/nav_commands/graph/not_found_line.rs:16",
        ("impact", false) => "tools crates/tool-nav/src/handlers/impact/impact_parts.rs:39",
        _ => "tools crates/tool-support/src/handlers/symbols/neighbour_parts.rs:53",
    }
}
