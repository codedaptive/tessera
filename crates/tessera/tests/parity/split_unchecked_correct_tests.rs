use std::collections::BTreeMap;

use crate::answer_key::AnswerKey;
use crate::correct_answer::CorrectAnswer;
use crate::split_unchecked_correct::split_unchecked_correct;

fn entry(id: &str, tool: &str, query: &str) -> CorrectAnswer {
    CorrectAnswer {
        id: id.into(),
        answer: AnswerKey::new(tool, query),
        under: "nodes".into(),
        fields: vec![("name".into(), id.into())],
    }
}

#[test]
fn split_unchecked_correct_preserves_entry_order_and_skip_reasons() {
    let entries = vec![
        entry("first", "node", "a"),
        entry("second", "search", "b"),
        entry("third", "node", "c"),
        entry("fourth", "search", "d"),
    ];
    let skipped = BTreeMap::from([
        (AnswerKey::new("node", "c"), "no c".into()),
        (AnswerKey::new("node", "a"), "no a".into()),
    ]);
    assert_eq!(
        split_unchecked_correct(entries, &skipped),
        (
            vec![entry("second", "search", "b"), entry("fourth", "search", "d")],
            vec![
                (entry("first", "node", "a"), "no a".into()),
                (entry("third", "node", "c"), "no c".into()),
            ],
        )
    );
}

#[test]
fn split_unchecked_correct_matches_both_tool_and_query() {
    let entries = vec![
        entry("match", "node", "same"),
        entry("other tool", "search", "same"),
        entry("other query", "node", "other"),
    ];
    let skipped = BTreeMap::from([(AnswerKey::new("node", "same"), "not served".into())]);
    assert_eq!(
        split_unchecked_correct(entries, &skipped),
        (
            vec![entry("other tool", "search", "same"), entry("other query", "node", "other")],
            vec![(entry("match", "node", "same"), "not served".into())],
        )
    );
}

#[test]
fn split_unchecked_correct_skips_each_entry_sharing_a_key() {
    let entries = vec![entry("one", "node", "a"), entry("two", "node", "a")];
    let skipped = BTreeMap::from([(AnswerKey::new("node", "a"), "not served".into())]);
    assert_eq!(
        split_unchecked_correct(entries, &skipped),
        (
            vec![],
            vec![
                (entry("one", "node", "a"), "not served".into()),
                (entry("two", "node", "a"), "not served".into()),
            ],
        )
    );
}

#[test]
fn split_unchecked_correct_ignores_skip_keys_without_entries() {
    let skipped = BTreeMap::from([(AnswerKey::new("node", "missing"), "not served".into())]);
    assert_eq!(split_unchecked_correct(vec![], &skipped), (vec![], vec![]));
}
