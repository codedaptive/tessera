use serde_json::{json, Value};

use crate::blast_repo::BlastRepo;
use crate::indexed_repo::IndexedRepo;
use ::tool_nav::handlers::callers::handle_callers::handle_callers;
use ::tool_nav::handlers::impact::handle_impact::handle_impact;
use ::tool_orphans::handlers::orphans::handle_orphans;

const SOURCE: &str = r#"
pub fn target() {}
pub fn first() { target(); }
pub fn second() { target(); }
pub fn top() { first(); }
pub fn lonely() {}
pub struct Widget;
impl Widget { pub fn action(&self) {} }
pub trait Speak { fn speak(&self); }
impl Speak for Widget { fn speak(&self) {} }
"#;

const NAME_TARGET: &str = "export function crossTarget() { return 1; }\nexport function localCaller() { crossTarget(); }\n";
const NAME_CALLER: &str = "export function crossCaller() { crossTarget(); }\n";

const UNRESOLVED: &str = r#"
pub enum Strategy { Literal(LiteralStrategy), Prefix(PrefixStrategy), Suffix(SuffixStrategy) }
use self::Strategy::*;
pub struct LiteralStrategy;
impl LiteralStrategy { pub fn is_match(&self, x: &str) -> bool { x.is_empty() } }
pub struct PrefixStrategy;
impl PrefixStrategy { pub fn is_match(&self, x: &str) -> bool { x.len() > 1 } }
pub struct SuffixStrategy;
impl SuffixStrategy { pub fn is_match(&self, x: &str) -> bool { x.len() > 2 } }
pub fn matches(strategy: &Strategy, x: &str) -> bool {
    match *strategy {
        Literal(ref s) => s.is_match(x),
        Prefix(ref s) => s.is_match(x),
        Suffix(ref s) => s.is_match(x),
    }
}
"#;

#[test]
fn callers_completeness() {
    let repo = IndexedRepo::new("completeness-callers", &[("src/lib.rs", SOURCE), ("src/unresolved.rs", UNRESOLVED), ("a.ts", NAME_TARGET), ("z.ts", NAME_CALLER)]);
    let project = repo.project();
    let mut failures = Vec::new();
    for (label, args, prefix, line) in [
        ("complete", json!({"symbol":"target"}), "", "Complete."),
        ("empty", json!({"symbol":"lonely"}), "No callers found in the index for \"lonely\"", "Complete."),
        ("inherent", json!({"symbol":"Widget::action"}), "", "Complete."),
        ("dynamic", json!({"symbol":"Widget::speak"}), "", "May be missing edges: dynamic dispatch can reach speak"),
        ("unresolved", json!({"symbol":"LiteralStrategy::is_match"}), "", "May be missing edges: 3 unresolved references named is_match"),
        ("limit", json!({"symbol":"target", "limit":1}), "", "May be missing edges: cut short by the limit of 1"),
        ("name-only", json!({"symbol":"crossTarget"}), "", "May be missing edges: 1 edge bound by name only"),
        ("name-only cut", json!({"symbol":"crossTarget", "limit":1}), "", "May be missing edges: cut short by the limit of 1"),
    ] {
        let result = handle_callers(&project, args.as_object().unwrap(), None);
        let text = &result.content[0].text;
        if label == "name-only cut" && (!text.contains("localCaller") || text.contains("crossCaller")) {
            failures.push(format!("{label}: expected only localCaller shown; got {text:?}"));
        }
        if result.is_error || !text.starts_with(prefix) || !text.ends_with(&format!("\n\n{line}")) {
            failures.push(format!("{label}: expected prefix {prefix:?}, final line {line:?}; got {text:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn impact_completeness() {
    let repo = IndexedRepo::new("completeness-impact", &[("src/lib.rs", SOURCE), ("src/unresolved.rs", UNRESOLVED), ("a.ts", NAME_TARGET), ("z.ts", NAME_CALLER), ("outside/other.rs", "pub fn outside() {}\n")]);
    let project = repo.project();
    let mut failures = Vec::new();
    for (label, args, prefix, line) in [
        ("complete", json!({"symbol":"lonely"}), "", "Complete."),
        ("focus-empty", json!({"symbol":"outside", "__cgSessionFocus":["src"]}), "No impact found in the index for \"outside\"", "Complete."),
        ("name-only", json!({"symbol":"crossTarget"}), "", "May be missing edges: 1 edge bound by name only"),
        ("depth", json!({"symbol":"target", "depth":1}), "", "May be missing edges: cut short by depth 1"),
        ("inherent", json!({"symbol":"Widget::action"}), "", "Complete."),
        ("dynamic", json!({"symbol":"Widget::speak"}), "", "May be missing edges: dynamic dispatch can reach speak"),
        ("unresolved", json!({"symbol":"LiteralStrategy::is_match"}), "", "May be missing edges: 3 unresolved references named is_match"),
    ] {
        let result = handle_impact(&project, args.as_object().unwrap(), None);
        let text = &result.content[0].text;
        if result.is_error || !text.starts_with(prefix) || !text.ends_with(&format!("\n\n{line}")) {
            failures.push(format!("{label}: expected prefix {prefix:?}, final line {line:?}; got {text:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn orphans_completeness() {
    let mut failures = Vec::new();
    for (label, added, count, line, completeness) in [
        ("empty", "", 0, "Complete.", json!({"complete":true,"reasons":[]})),
        ("complete", "pub fn orphaned_function() {}\n", 1, "Complete.", json!({"complete":true,"reasons":[]})),
        ("inherent", "impl Widget { pub fn action(&self) {} }\n", 1, "Complete.", json!({"complete":true,"reasons":[]})),
        ("dynamic", "impl Widget { fn speak(&self) {} }\n", 1, "May be missing edges: dynamic dispatch can reach speak", json!({"complete":false,"reasons":[{"kind":"dynamic","detail":"dynamic dispatch can reach speak"}]})),
    ] {
        let repo = BlastRepo::new(&format!("completeness-orphans-{label}"));
        repo.write("src/lib.rs", "pub struct Widget;\n");
        repo.commit("base");
        repo.git(&["tag", "base"]);
        repo.write("src/lib.rs", &format!("pub struct Widget;\n{added}"));
        if !added.is_empty() {
            repo.commit("add symbol");
        }
        repo.index();
        let project = repo.project();
        for format in ["text", "json"] {
            let args = json!({"base":"base", "format":format});
            let result = handle_orphans(&project, args.as_object().unwrap(), None);
            let text = &result.content[0].text;
            if result.is_error {
                failures.push(format!("{label}/{format}: tool error {text:?}"));
                continue;
            }
            if format == "text" {
                for expected in [format!("symbols with no callers found ({count})"), "symbols with no callers found unless the guess is right (0)".to_string()] {
                    if !text.lines().any(|actual| actual == expected) {
                        failures.push(format!("{label}/text: missing {expected:?}; got {text:?}"));
                    }
                }
                if !text.ends_with(&format!("{line}\n")) {
                    failures.push(format!("{label}/text: expected last line {line:?}; got {text:?}"));
                }
            } else {
                match serde_json::from_str::<Value>(text) {
                    Ok(value) if value.get("completeness") == Some(&completeness) => {}
                    _ => failures.push(format!("{label}/json: expected {completeness}; got {text:?}")),
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn tool_completeness_warning_only() {
    let repo = BlastRepo::new("completeness-warning-only");
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.write("src/broken.rs", "}\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", "pub fn target() {}\npub fn orphaned_function() {}\n");
    repo.commit("add symbol");
    repo.index();
    let project = repo.project();
    let broken = project.graph().store().file_by_path("src/broken.rs").unwrap().unwrap();
    let errors = broken.errors.unwrap();
    assert!(!errors.is_empty() && errors.iter().all(|e| e.severity == ::shared::Severity::Warning), "{errors:?}");
    let mut failures = Vec::new();
    for (label, result) in [
        ("callers", handle_callers(&project, json!({"symbol":"target"}).as_object().unwrap(), None)),
        ("impact", handle_impact(&project, json!({"symbol":"target"}).as_object().unwrap(), None)),
        ("orphans", handle_orphans(&project, json!({"base":"base"}).as_object().unwrap(), None)),
    ] {
        let text = &result.content[0].text;
        if result.is_error || text.lines().last() != Some("Complete.") {
            failures.push(format!("{label}: expected Complete.; got {text:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
