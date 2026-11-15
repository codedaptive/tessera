use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::cli_reference::cli_reference;

fn key(query: &str) -> AnswerKey {
    AnswerKey::new("search", query)
}

fn set(entries: &[(&str, &str)]) -> AnswerSet {
    entries.iter().map(|(query, text)| (key(query), (*text).into())).collect()
}

#[test]
fn cli_reference_adds_eligible_answers_and_returns_keys_in_order() {
    let mut left = AnswerSet::new();
    let skips = set(&[("z", "no MCP form"), ("a", "no MCP form")]);
    let right = set(&[("z", "right z"), ("a", "right a")]);
    let cli = set(&[("z", "cli z"), ("a", "cli a")]);

    assert_eq!(cli_reference(&mut left, &skips, &right, &cli), vec![key("a"), key("z")]);
    assert_eq!(left, set(&[("a", "cli a"), ("z", "cli z")]));
}

#[test]
fn cli_reference_preserves_an_existing_left_answer() {
    let mut left = set(&[("q", "left")]);
    let skips = set(&[("q", "no MCP form")]);
    let right = set(&[("q", "right")]);
    let cli = set(&[("q", "cli")]);

    assert!(cli_reference(&mut left, &skips, &right, &cli).is_empty());
    assert_eq!(left, set(&[("q", "left")]));
}

#[test]
fn cli_reference_does_not_add_a_key_missing_on_the_right() {
    let mut left = AnswerSet::new();
    let skips = set(&[("q", "no MCP form")]);
    let cli = set(&[("q", "cli")]);

    assert!(cli_reference(&mut left, &skips, &AnswerSet::new(), &cli).is_empty());
    assert!(left.is_empty());
}

#[test]
fn cli_reference_does_not_add_a_key_missing_from_cli() {
    let mut left = AnswerSet::new();
    let skips = set(&[("q", "no MCP form")]);
    let right = set(&[("q", "right")]);

    assert!(cli_reference(&mut left, &skips, &right, &AnswerSet::new()).is_empty());
    assert!(left.is_empty());
}

#[test]
fn zut_cli_reference_fills_unskipped_missing_answers_in_key_order() {
    let mut left = AnswerSet::new();
    let right = set(&[("z", "right z"), ("a", "right a")]);
    let cli = set(&[("z", "cli z"), ("a", "cli a")]);

    assert_eq!(cli_reference(&mut left, &AnswerSet::new(), &right, &cli), vec![key("a"), key("z")]);
    assert_eq!(left, set(&[("a", "cli a"), ("z", "cli z")]));
}
