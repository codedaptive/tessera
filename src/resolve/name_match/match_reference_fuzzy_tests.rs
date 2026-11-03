//! `match_reference` falls to `match_fuzzy` after exact name for Swift and Objective-C (fork `matchReferenceInner`
//! step 4); the other languages wait for their filters.

use super::match_reference;
use crate::resolve::rust::RustMemo;
use crate::resolve::swift::type_visibility::SwiftMemo;
use crate::resolve::test_support::{context_of, node, uref};
use crate::resolve::types::{ResolvedBy, UnresolvedRef};
use crate::shared::{EdgeKind, Language, Node, NodeKind};

/// A method `Loader::start`, which an `imports` reference never reaches by exact name (no language imports a member).
fn start(file: &str, language: Language) -> Node {
    node(
        "m",
        NodeKind::Method,
        "start",
        "Loader::start",
        file,
        language,
        1,
    )
}

fn import(file: &str, language: Language) -> UnresolvedRef {
    uref("file", "start", EdgeKind::Imports.into(), file, language, 1)
}

fn answer(r: &UnresolvedRef, nodes: Vec<Node>) -> Option<(String, ResolvedBy, f64)> {
    match_reference(r, &context_of(nodes), &SwiftMemo::default(), &RustMemo::default())
        .map(|m| (m.target_node_id, m.resolved_by, m.confidence))
}

#[test]
fn swift_and_objc_fall_to_the_fuzzy_match_when_exact_name_has_nothing() {
    let swift = answer(
        &import("App/Main.swift", Language::Swift),
        vec![start("App/Loader.swift", Language::Swift)],
    );
    assert_eq!(swift, Some(("m".into(), ResolvedBy::Fuzzy, 0.5)));
    let objc = answer(
        &import("SD/Main.m", Language::Objc),
        vec![start("SD/Loader.m", Language::Objc)],
    );
    assert_eq!(objc, Some(("m".into(), ResolvedBy::Fuzzy, 0.5)));
}

#[test]
fn other_languages_have_no_fuzzy_match_yet() {
    let ts = answer(
        &import("src/main.ts", Language::Typescript),
        vec![start("src/loader.ts", Language::Typescript)],
    );
    assert_eq!(ts, None);
}
