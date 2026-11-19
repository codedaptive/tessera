//! The checked-in R-1 list on rows 3 and 11: each excuses only its own corpus answers.
use crate::read_known_differences::read_known_differences;
use crate::split_known::split_known;
use crate::unit::split_known_tests::missing;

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
