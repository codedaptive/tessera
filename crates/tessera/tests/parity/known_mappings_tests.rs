//! R-1 rows 1 and 5 are handled by normalising Tessera's answers: after it, an answer differing only in the
//! program name or the index file name equals the fork's.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::compare_answer_sets::compare_answer_sets;
use crate::known_mappings::known_mappings;
use crate::normalise_text::normalise_text;
use crate::read_known_differences::read_known_differences;

fn checked_in_mappings() -> Vec<(String, String)> {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/parity/known-differences.tsv"
    ));
    known_mappings(&read_known_differences(&text.unwrap()).unwrap())
}

#[test]
fn only_normalise_rows_give_mappings() {
    assert_eq!(
        checked_in_mappings(),
        vec![
            ("tessera ".to_string(), "codegraph ".to_string()),
            ("tessera.db".to_string(), "codegraph.db".to_string())
        ]
    );
}

#[test]
fn a_tessera_answer_differing_only_in_rows_1_and_5_compares_equal_after_normalising() {
    let mut subs = vec![("/w/run".to_string(), "<RUN>".to_string())];
    subs.extend(checked_in_mappings());
    let fork = "Index: <RUN>/repo/.codegraph/codegraph.db\nRun `codegraph sync` to update.\n";
    let tessera = normalise_text(
        "Index: /w/run/repo/.codegraph/tessera.db\nRun `tessera sync` to update.\n",
        &subs,
    );
    let set = |t: &str| -> AnswerSet {
        [(AnswerKey::new("status", "text"), t.to_string())]
            .into_iter()
            .collect()
    };
    assert_eq!(compare_answer_sets(&set(fork), &set(&tessera)), vec![]);
}

#[test]
fn any_other_tessera_spelling_still_differs() {
    let subs = checked_in_mappings();
    let tessera = normalise_text("Run `tessera-sync` now.\n", &subs);
    assert_eq!(tessera, "Run `tessera-sync` now.\n");
}
