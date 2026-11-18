//! The R-1 list on hand-made differences: a difference in an answer a row names is known, anything else is a
//! failure, and a row handled by normalising excuses nothing at comparison time.
use crate::answer_key::AnswerKey;
use crate::difference::Difference;
use crate::known_difference::KnownDifference;
use crate::read_known_differences::read_known_differences;
use crate::split_known::split_known;

fn row(id: &str, answers: &[&str], normalise: Option<(&str, &str)>) -> KnownDifference {
    KnownDifference {
        id: id.into(),
        normalise: normalise.map(|(a, b)| (a.into(), b.into())),
        answers: answers.iter().map(|a| a.to_string()).collect(),
        where_shown: "w".into(),
        difference: "d".into(),
        reason: "kernel".into(),
        source: "s".into(),
    }
}

fn missing(tool: &str, query: &str) -> Difference {
    Difference::MissingRight {
        key: AnswerKey::new(tool, query),
    }
}

#[test]
fn zit_checked_in_known_row_3_excuses_only_queuekit_corpus_answers() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/parity/known-differences.tsv"
    ))
    .unwrap();
    let known = read_known_differences(&text).unwrap();
    let flat = missing("files", "queuekit-flat");
    let grouped = missing("files", "queuekit-grouped");
    let status = missing("status", "text");
    let (failures, excused) = split_known(
        vec![flat.clone(), grouped.clone(), status.clone()],
        &known,
        "corpus",
    );
    let (swift_failures, swift_excused) = split_known(vec![flat.clone()], &known, "swift");
    assert_eq!(swift_failures, vec![flat.clone()]);
    assert!(swift_excused.is_empty());
    assert_eq!(failures, vec![status]);
    assert_eq!(excused.len(), 2);
    assert_eq!(excused[0].0, flat);
    assert!(excused[0].1.starts_with("#3 "));
    assert_eq!(excused[1].0, grouped);
    assert!(excused[1].1.starts_with("#3 "));
}

#[test]
fn zit_checked_in_known_row_11_excuses_only_the_embedding_provider_corpus_answer() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/parity/known-differences.tsv"
    ))
    .unwrap();
    let known = read_known_differences(&text).unwrap();
    let embedding_provider = missing("implementations", "embedding-provider");
    let other = missing("implementations", "other");
    let status = missing("status", "text");
    let (failures, excused) = split_known(
        vec![embedding_provider.clone(), other.clone(), status.clone()],
        &known,
        "corpus",
    );
    let (swift_failures, swift_excused) =
        split_known(vec![embedding_provider.clone()], &known, "swift");
    assert_eq!(swift_failures, vec![embedding_provider.clone()]);
    assert!(swift_excused.is_empty());
    assert_eq!(failures, vec![other, status]);
    assert_eq!(excused.len(), 1);
    assert_eq!(excused[0].0, embedding_provider);
    assert!(excused[0].1.starts_with("#11 "));
}

#[test]
fn zut_a_difference_in_a_named_answer_is_known_with_the_rows_id_and_reason() {
    let (failures, excused) = split_known(
        vec![missing("search", "type")],
        &[row("3", &["search/type@swift"], None)],
        "swift",
    );
    assert!(failures.is_empty());
    assert_eq!(
        excused,
        vec![(missing("search", "type"), "#3 kernel".to_string())]
    );
}

#[test]
fn zut_a_difference_no_row_names_is_a_failure() {
    let (failures, excused) = split_known(
        vec![missing("search", "other")],
        &[row("3", &["search/type@swift"], None)],
        "swift",
    );
    assert_eq!(failures, vec![missing("search", "other")]);
    assert!(excused.is_empty());
}

#[test]
fn zut_a_row_for_another_language_excuses_nothing() {
    let (failures, _) = split_known(
        vec![missing("search", "type")],
        &[row("3", &["search/type@rust"], None)],
        "swift",
    );
    assert_eq!(failures.len(), 1);
}

#[test]
fn zut_star_parts_match_any_tool_query_or_language() {
    let known = [
        row("3", &["*/*@swift"], None),
        row("2", &["explore/*@*"], None),
    ];
    let diffs = vec![missing("node", "a"), missing("explore", "b/c")];
    let (failures, excused) = split_known(diffs.clone(), &known, "swift");
    assert!(failures.is_empty());
    assert_eq!(excused.len(), 2);
    let (failures, _) = split_known(diffs, &known, "corpus");
    assert_eq!(failures, vec![missing("node", "a")]);
}

#[test]
fn zut_rows_naming_no_answer_and_normalised_rows_excuse_nothing() {
    let known = [
        row("2", &[], None),
        row("5", &[], Some(("tessera.db", "codegraph.db"))),
    ];
    let diffs = vec![missing("a", "1"), missing("b", "2")];
    let (failures, excused) = split_known(diffs.clone(), &known, "swift");
    assert_eq!(failures, diffs);
    assert!(excused.is_empty());
}
