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
        Literal(ref s) => { s.never_defined(x); s.is_match(x) },
        Prefix(ref s) => s.is_match(x),
        Suffix(ref s) => s.is_match(x),
    }
}
"#;

#[test]
fn callers_completeness() {
    let repo = IndexedRepo::new("completeness-callers", &[("src/lib.rs", SOURCE), ("src/unresolved.rs", UNRESOLVED), ("a.ts", NAME_TARGET), ("z.ts", NAME_CALLER)]);
    let project = repo.project();
    assert_eq!(project.graph().store().failed_references_named(&["never_defined"]).unwrap().len(), 1);
    let mut failures = Vec::new();
    for (label, args, prefix, line) in [
        ("complete", json!({"symbol":"target"}), "", "Complete."),
        ("empty", json!({"symbol":"lonely"}), "No callers found in the index for \"lonely\"", "Complete."),
        ("inherent", json!({"symbol":"Widget::action"}), "", "Complete."),
        ("dynamic", json!({"symbol":"Widget::speak"}), "", "May be missing edges: dynamic dispatch can reach speak"),
        ("unresolved", json!({"symbol":"LiteralStrategy::is_match"}), "", "May be missing edges: 3 unresolved references named is_match"),
        ("missing unresolved", json!({"symbol":"never_defined"}), "Symbol \"never_defined\" not found in the codebase", "May be missing edges: 1 unresolved reference named never_defined"),
        ("missing qualified unresolved", json!({"symbol":"LiteralStrategy::never_defined"}), "Symbol \"LiteralStrategy::never_defined\" not found in the codebase", "May be missing edges: 1 unresolved reference named LiteralStrategy::never_defined"),
        ("limit", json!({"symbol":"target", "limit":1}), "", "May be missing edges: cut short by the limit of 1"),
        ("name-only", json!({"symbol":"crossTarget"}), "", "May be missing edges: 1 edge bound by name only"),
        ("name-only cut", json!({"symbol":"crossTarget", "limit":1}), "", "May be missing edges: cut short by the limit of 1"),
    ] {
        let result = handle_callers(&project, args.as_object().unwrap(), None);
        let text = &result.content[0].text;
        if label == "name-only cut" && (!text.contains("localCaller") || text.contains("crossCaller")) {
            failures.push(format!("{label}: expected only localCaller shown; got {text:?}"));
        }
        if result.is_error || !text.starts_with(prefix) || !text.ends_with(&format!("\n\n{line}\nIndex: no revision write 1")) {
            failures.push(format!("{label}: expected prefix {prefix:?}, completeness {line:?} and index state; got {text:?}"));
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
        ("missing unresolved", json!({"symbol":"never_defined"}), "Symbol \"never_defined\" not found in the codebase", "May be missing edges: 1 unresolved reference named never_defined"),
        ("missing qualified unresolved", json!({"symbol":"LiteralStrategy::never_defined"}), "Symbol \"LiteralStrategy::never_defined\" not found in the codebase", "May be missing edges: 1 unresolved reference named LiteralStrategy::never_defined"),
    ] {
        let result = handle_impact(&project, args.as_object().unwrap(), None);
        let text = &result.content[0].text;
        if result.is_error || !text.starts_with(prefix) || !text.ends_with(&format!("\n\n{line}\nIndex: no revision write 1")) {
            failures.push(format!("{label}: expected prefix {prefix:?}, completeness {line:?} and index state; got {text:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn missing_json_completeness() {
    let repo = IndexedRepo::new("completeness-missing-json", &[("src/unresolved.rs", UNRESOLVED)]);
    let project = repo.project();
    let mut failures = Vec::new();
    for (tool, symbol) in [
        ("callers", "never_defined"),
        ("callers", "LiteralStrategy::never_defined"),
        ("impact", "never_defined"),
        ("impact", "LiteralStrategy::never_defined"),
    ] {
        let args = json!({"symbol": symbol, "format": "json"});
        let result = match tool {
            "callers" => handle_callers(&project, args.as_object().unwrap(), None),
            _ => handle_impact(&project, args.as_object().unwrap(), None),
        };
        let text = &result.content[0].text;
        let expected = json!({"complete": false, "reasons": [{
            "kind": "unresolved", "detail": format!("1 unresolved reference named {symbol}")
        }]});
        match serde_json::from_str::<Value>(text) {
            Ok(value) if value.get("completeness") == Some(&expected) => {}
            _ => failures.push(format!("{tool}/{symbol}: expected {expected}; got {text:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn orphans_completeness() {
    let mut failures = Vec::new();
    for (label, added, count, guessed, line, completeness) in [
        ("empty", "", 0, 0, "Complete.", json!({"complete":true,"reasons":[]})),
        ("complete", "pub fn orphaned_function() {}\n", 1, 0, "Complete.", json!({"complete":true,"reasons":[]})),
        ("inherent", "impl Widget { pub fn action(&self) {} }\n", 1, 0, "Complete.", json!({"complete":true,"reasons":[]})),
        ("dynamic", "impl Widget { fn speak(&self) {} }\n", 1, 0, "May be missing edges: dynamic dispatch can reach speak", json!({"complete":false,"reasons":[{"kind":"dynamic","detail":"dynamic dispatch can reach speak"}]})),
        ("name-only", "", 0, 1, "May be missing edges: 1 edge bound by name only", json!({"complete":false,"reasons":[{"kind":"name-only","detail":"1 edge bound by name only"}]})),
        ("unresolved", "", 0, 1, "May be missing edges: 3 unresolved references named is_match", json!({"complete":false,"reasons":[{"kind":"unresolved","detail":"3 unresolved references named is_match"}]})),
    ] {
        let repo = BlastRepo::new(&format!("completeness-orphans-{label}"));
        repo.write("src/lib.rs", "pub struct Widget;\n");
        let method = "impl LiteralStrategy { pub fn is_match(&self, x: &str) -> bool { x.is_empty() } }\n";
        if label == "name-only" { repo.write("z.ts", NAME_CALLER); }
        if label == "unresolved" { repo.write("src/unresolved.rs", &UNRESOLVED.replace(method, "")); }
        repo.commit("base");
        repo.git(&["tag", "base"]);
        repo.write("src/lib.rs", &format!("pub struct Widget;\n{added}"));
        if label == "name-only" { repo.write("a.ts", "export function crossTarget() { return 1; }\n"); }
        if label == "unresolved" { repo.write("src/extra.rs", method); }
        if !added.is_empty() || label == "name-only" || label == "unresolved" {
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
                for expected in [format!("symbols with no callers found ({count})"), format!("symbols with no callers found unless the guess is right ({guessed})")] {
                    if !text.lines().any(|actual| actual == expected) {
                        failures.push(format!("{label}/text: missing {expected:?}; got {text:?}"));
                    }
                }
                if !text.ends_with(&format!("{line}\nIndex: no revision write 1\n")) {
                    failures.push(format!("{label}/text: expected completeness {line:?} and index state; got {text:?}"));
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
fn tool_completeness_parse_failure() {
    let repo = BlastRepo::new("completeness-parse-failure");
    repo.write("src/lib.rs", "pub fn target() {}\n");
    repo.write("src/broken.rs", "}\n");
    repo.commit("base");
    repo.git(&["tag", "base"]);
    repo.write("src/lib.rs", "pub fn target() {}\npub fn orphaned_function() {}\n");
    repo.commit("add symbol");
    repo.index();
    let store = ::store::Store::open_writer(&::store::location::database_path(&repo.root)).unwrap();
    let mut file = store.file_by_path("src/broken.rs").unwrap().unwrap();
    file.errors = Some(vec![::shared::ExtractionError {
        message: "extraction failed".into(), file_path: Some("src/broken.rs".into()),
        line: None, column: None, severity: ::shared::Severity::Error, code: None,
    }]);
    store.write_batch(&::store::StoreBatch { files: &[file], ..Default::default() }).unwrap();
    // The fixture starts a job it never finishes, so the answer also reads incomplete-index.
    store.begin_index_job(1_700_000_000_000).unwrap();
    let project = repo.project();
    let mut failures = Vec::new();
    for (label, result) in [
        ("callers", handle_callers(&project, json!({"symbol":"target"}).as_object().unwrap(), None)),
        ("impact", handle_impact(&project, json!({"symbol":"target"}).as_object().unwrap(), None)),
        ("orphans", handle_orphans(&project, json!({"base":"base"}).as_object().unwrap(), None)),
    ] {
        let text = &result.content[0].text;
        let line = "May be missing edges: 1 file failed to parse; the index's last build or sync did not finish";
        if result.is_error || !text.trim_end().ends_with(&format!("{line}\nIndex: no revision write 1")) {
            failures.push(format!("{label}: expected {line:?} and index state; got {text:?}"));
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
    // The fixture starts a job it never finishes, so the answer reads incomplete-index.
    ::store::Store::open_writer(&::store::location::database_path(&repo.root)).unwrap().begin_index_job(1_700_000_000_000).unwrap();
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
        if result.is_error || !text.trim_end().ends_with("May be missing edges: the index's last build or sync did not finish\nIndex: no revision write 1") {
            failures.push(format!("{label}: expected incomplete index and its state; got {text:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
