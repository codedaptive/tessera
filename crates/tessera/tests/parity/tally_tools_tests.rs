//! The per-tool tally over a hand-made comparison outcome: every key either set answers counts once for its tool, as
//! skipped (not compared) or compared, and a compared one as equal, known or different; a K-28 tag counts as K-28
//! and still as different (a tag labels, it excuses nothing). One row per tool, in tool name order.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::difference::Difference;
use crate::parity_outcome::ParityOutcome;
use crate::tally_tools::tally_tools;
use crate::tool_tally::ToolTally;

fn key(tool: &str, query: &str) -> AnswerKey {
    AnswerKey::new(tool, query)
}

fn set(answers: &[(&str, &str, &str)]) -> AnswerSet {
    answers
        .iter()
        .map(|(t, q, text)| (key(t, q), text.to_string()))
        .collect()
}

fn row(tool: &str, n: [usize; 6]) -> ToolTally {
    ToolTally {
        tool: tool.into(),
        compared: n[0],
        equal: n[1],
        different: n[2],
        known: n[3],
        skipped: n[4],
        k28: n[5],
    }
}

/// callers: a differs (K-28), b equal, c missing on the right but known. node: n skipped. search: s differs (K-28,
/// empty right), t missing on the right (not skipped), u only on the right. status: equal.
fn outcome() -> ParityOutcome {
    let left = set(&[
        ("callers", "a", "x\ny\n"),
        ("callers", "b", "same\n"),
        ("callers", "c", "l1\n"),
        ("node", "n", "n\n"),
        ("search", "s", "r1\nr2\n"),
        ("search", "t", "t\n"),
        ("status", "text", "**Pending resolution:** 3\n"),
    ]);
    let right = set(&[
        ("callers", "a", "x\n"),
        ("callers", "b", "same\n"),
        ("search", "s", ""),
        ("search", "u", "u\n"),
        ("status", "text", "**Pending resolution:** 3\n"),
    ]);
    ParityOutcome {
        left,
        right,
        differences: vec![
            (
                Difference::Differs {
                    key: key("callers", "a"),
                    line: 2,
                    left: "y".into(),
                    right: String::new(),
                },
                Some("K-28 (unresolved references)"),
            ),
            (
                Difference::Differs {
                    key: key("search", "s"),
                    line: 1,
                    left: "r1".into(),
                    right: String::new(),
                },
                Some("K-28 (search missing results)"),
            ),
            (
                Difference::MissingRight {
                    key: key("search", "t"),
                },
                None,
            ),
            (
                Difference::MissingLeft {
                    key: key("search", "u"),
                },
                None,
            ),
        ],
        known: vec![(
            Difference::MissingRight {
                key: key("callers", "c"),
            },
            "#4 kernel".to_string(),
        )],
        cli: Vec::new(),
        skipped: vec![(key("node", "n"), "not served: --fresh".to_string())],
    }
}

#[test]
fn tally_tools_counts_each_tool_compared_equal_different_known_skipped_and_k28() {
    assert_eq!(
        tally_tools(&outcome()),
        vec![
            //                compared equal different known skipped k28
            row("callers", [3, 1, 1, 1, 0, 1]),
            row("node", [0, 0, 0, 0, 1, 0]),
            row("search", [3, 0, 3, 0, 0, 1]),
            row("status", [1, 1, 0, 0, 0, 0]),
        ]
    );
}

#[test]
fn tally_tools_counts_cli_answers_as_ordinary_compared_answers() {
    let mut o = outcome();
    o.cli = vec![key("callers", "a"), key("callers", "b")];
    assert_eq!(tally_tools(&o), vec![
        row("callers", [3, 1, 1, 1, 0, 1]),
        row("node", [0, 0, 0, 0, 1, 0]),
        row("search", [3, 0, 3, 0, 0, 1]),
        row("status", [1, 1, 0, 0, 0, 0]),
    ]);
}

#[test]
fn tally_tools_counts_a_skip_absent_from_both_answer_sets() {
    let outcome = ParityOutcome {
        left: AnswerSet::new(),
        right: AnswerSet::new(),
        differences: Vec::new(),
        known: Vec::new(),
        cli: Vec::new(),
        skipped: vec![(key("checkpoint", "plain"), "no MCP tool".into())],
    };
    assert_eq!(tally_tools(&outcome), vec![row("checkpoint", [0, 0, 0, 0, 1, 0])]);
}

#[test]
fn tally_tools_of_two_equal_sets_counts_everything_equal() {
    let both = set(&[("files", "flat", "a\n"), ("files", "tree", "b\n")]);
    let got = tally_tools(&ParityOutcome {
        left: both.clone(),
        right: both,
        differences: Vec::new(),
        known: Vec::new(),
        cli: Vec::new(),
        skipped: Vec::new(),
    });
    assert_eq!(got, vec![row("files", [2, 2, 0, 0, 0, 0])]);
}
