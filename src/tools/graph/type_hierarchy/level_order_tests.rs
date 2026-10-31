//! `locale_compare` and `sort_level`: the orders below were read from Node's `localeCompare` (ICU root).

use std::cmp::Ordering::{Greater, Less};

use crate::shared::{EdgeKind, Language, NodeKind};
use crate::tools::graph::test_support::{edge, node};

use super::hierarchy_edges::to_entry;
use super::level_order::{locale_compare, sort_level};

fn sorted(words: &[&str]) -> Vec<String> {
    let mut out: Vec<String> = words.iter().map(|w| w.to_string()).collect();
    out.sort_by(|a, b| locale_compare(a, b));
    out
}

#[test]
fn ignores_case_first_then_puts_lowercase_first() {
    assert_eq!(locale_compare("apple", "Banana"), Less);
    assert_eq!(locale_compare("Banana", "apple"), Greater);
    assert_eq!(sorted(&["AB", "Ab", "aB", "ab"]), ["ab", "aB", "Ab", "AB"]);
}

#[test]
fn punctuation_in_icu_order_then_digits_then_letters() {
    let words = [
        "h/x.go",
        "a$b",
        "AB",
        "a1",
        "a/b",
        "a.b",
        "a-b",
        "a_b",
        "a b",
        "a",
        "ab",
        "aB",
        "Ab",
        "h_v2/x.go",
    ];
    assert_eq!(
        sorted(&words),
        [
            "a",
            "a b",
            "a_b",
            "a-b",
            "a.b",
            "a/b",
            "a$b",
            "a1",
            "ab",
            "aB",
            "Ab",
            "AB",
            "h_v2/x.go",
            "h/x.go"
        ]
    );
    let all: Vec<String> = "$~|>=<+^`%#&\\/*@}{][)(\"'.?!:;,-_"
        .chars()
        .map(String::from)
        .collect();
    let all: Vec<&str> = all.iter().map(String::as_str).collect();
    assert_eq!(sorted(&all).concat(), "_-,;:!?.'\"()[]{}@*/\\&#%`^+<=>|~$");
}

#[test]
fn a_level_sorts_extends_first_then_name_then_file_then_line() {
    let ts = Language::Typescript;
    let entry = |id: &str, name: &str, path: &str, line, kind| {
        to_entry(
            node(id, NodeKind::Class, name, name, path, ts, line),
            1,
            "focus",
            edge(id, "focus", kind, None),
        )
    };
    let mut level = vec![
        entry("i", "Alpha", "src/a.ts", 1, EdgeKind::Implements),
        entry("late", "Beta", "src/h/x.ts", 9, EdgeKind::Extends),
        entry("early", "Beta", "src/h/x.ts", 2, EdgeKind::Extends),
        entry("v2", "Beta", "src/h_v2/x.ts", 5, EdgeKind::Extends),
    ];
    sort_level(&mut level);
    let ids: Vec<&str> = level.iter().map(|e| e.node.id.as_str()).collect();
    assert_eq!(ids, ["v2", "early", "late", "i"]);
}
