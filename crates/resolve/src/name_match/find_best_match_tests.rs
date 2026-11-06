//! Candidate scoring: same file, proximity, language and kind, as the fork's `findBestMatch`.

use super::find_best_match::find_best_match;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn func(id: &str, file: &str, language: Language, line: u32) -> Node {
    node(
        id,
        NodeKind::Function,
        "go",
        &format!("{file}::go"),
        file,
        language,
        line,
    )
}

fn call(file: &str, language: Language) -> ::resolve_base::types::UnresolvedRef {
    uref("x", "go", EdgeKind::Calls.into(), file, language, 5)
}

fn best<'a>(r: &::resolve_base::types::UnresolvedRef, nodes: &'a [Node]) -> Option<&'a str> {
    let refs: Vec<&Node> = nodes.iter().collect();
    find_best_match(r, &refs).map(|n| n.id.as_str())
}

#[test]
fn the_callers_own_file_beats_a_nearer_directory() {
    let nodes = [
        func("near", "a/b/other.py", Language::Python, 1),
        func("same", "a/me.py", Language::Python, 1),
    ];
    assert_eq!(
        best(&call("a/me.py", Language::Python), &nodes),
        Some("same")
    );
}

#[test]
fn directory_proximity_picks_the_same_module() {
    let nodes = [
        func("b", "apps/app_b/src/s.py", Language::Python, 15),
        func("a", "apps/app_a/src/s.py", Language::Python, 10),
    ];
    assert_eq!(
        best(&call("apps/app_a/src/h.py", Language::Python), &nodes),
        Some("a")
    );
}

#[test]
fn a_same_language_candidate_beats_a_cross_language_one() {
    let nodes = [
        func("ts", "a/me.ts", Language::Typescript, 1),
        func("py", "z/far.py", Language::Python, 1),
    ];
    assert_eq!(
        best(&call("a/caller.py", Language::Python), &nodes),
        Some("py")
    );
}

#[test]
fn all_cross_language_candidates_far_away_score_below_the_floor() {
    let nodes = [
        func("a", "x/a.ts", Language::Typescript, 1),
        func("b", "y/b.ts", Language::Typescript, 1),
    ];
    assert_eq!(best(&call("q/c.py", Language::Python), &nodes), None);
}

#[test]
fn a_call_prefers_a_callable_over_a_class() {
    let class = node(
        "c",
        NodeKind::Class,
        "go",
        "m.py::go",
        "m.py",
        Language::Python,
        1,
    );
    let nodes = [class, func("f", "n.py", Language::Python, 1)];
    assert_eq!(best(&call("z/x.py", Language::Python), &nodes), Some("f"));
}

#[test]
fn the_nearer_line_in_the_same_file_wins() {
    let nodes = [
        func("far", "m.py", Language::Python, 100),
        func("near", "m.py", Language::Python, 4),
    ];
    assert_eq!(best(&call("m.py", Language::Python), &nodes), Some("near"));
}

#[test]
fn a_tie_between_copies_goes_to_the_callers_own_copy() {
    let mk = |id: &str, file: &str| {
        node(
            id,
            NodeKind::Function,
            "go",
            "flymod::go",
            file,
            Language::C,
            1,
        )
    };
    // Proximity is capped at 80 (six shared directories), so both copies score alike on a deep tree.
    let nodes = [mk("a", "p/q/r/s/t/u/v0/m.c"), mk("b", "p/q/r/s/t/u/v1/m.c")];
    assert_eq!(
        best(&call("p/q/r/s/t/u/v1/main.c", Language::C), &nodes),
        Some("b")
    );
}
