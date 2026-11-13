//! Reading the R-1 list, and the checked-in list carrying Orc-Tessera's rows.
use crate::known_difference::KnownDifference;
use crate::read_known_differences::read_known_differences;

fn row(handling: &str) -> String {
    format!("7\t{handling}\twhere\twhat\twhy\tsource\n")
}

#[test]
fn an_answers_row_is_read_with_its_patterns() {
    let got = read_known_differences(&format!(
        "# c\n\n{}",
        row("answers:search/type@swift,*/*@rust")
    ))
    .unwrap();
    assert_eq!(
        got,
        vec![KnownDifference {
            id: "7".into(),
            normalise: None,
            answers: vec!["search/type@swift".into(), "*/*@rust".into()],
            where_shown: "where".into(),
            difference: "what".into(),
            reason: "why".into(),
            source: "source".into(),
        }]
    );
}

#[test]
fn a_normalise_row_reads_its_mapping_with_spaces_spelled_out() {
    let got = read_known_differences(&row("normalise:tessera\\s=>codegraph\\s")).unwrap();
    assert_eq!(
        got[0].normalise,
        Some(("tessera ".into(), "codegraph ".into()))
    );
    assert!(got[0].answers.is_empty());
}

#[test]
fn answers_dash_names_no_answer() {
    assert!(read_known_differences(&row("answers:-")).unwrap()[0]
        .answers
        .is_empty());
}

#[test]
fn malformed_rows_are_errors_naming_their_line() {
    assert_eq!(
        read_known_differences("# c\n1\tanswers:-\twhere\n").unwrap_err(),
        "known differences line 2: want id, handling, where, difference, reason, source"
    );
    assert!(read_known_differences(&row("answers:search-type")).is_err());
    assert!(read_known_differences(&row("answers:search/type@")).is_err());
    assert!(read_known_differences(&row("normalise:tessera")).is_err());
    assert!(read_known_differences(&row("normalise:=>codegraph")).is_err());
    assert!(read_known_differences(&row("excuse:everything")).is_err());
}

#[test]
fn the_checked_in_list_has_corpus_answers_and_rows_1_5_and_10_normalised() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/parity/known-differences.tsv"
    ));
    let rows = read_known_differences(&text.unwrap()).unwrap();
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["1", "2", "3", "4", "5", "6", "10", "15", "16"]);
    assert_eq!(
        rows[0].normalise,
        Some(("tessera ".into(), "codegraph ".into()))
    );
    assert_eq!(
        rows[4].normalise,
        Some(("tessera.db".into(), "codegraph.db".into()))
    );
    assert_eq!(rows[2].normalise, None);
    assert_eq!(
        rows[2].answers,
        ["files/queuekit-flat@corpus", "files/queuekit-grouped@corpus"]
    );
    assert_eq!(
        rows[6].normalise,
        Some((
            "**Backend:** PersistenceKit (SQLite) — full WAL + search sidecar".into(),
            "**Backend:** node:sqlite (Node built-in) — full WAL + FTS5".into(),
        ))
    );
    assert!(rows[6].answers.is_empty());
    let listed = [&rows[1], &rows[3], &rows[5], &rows[7], &rows[8]];
    assert!(listed
        .iter()
        .all(|r| r.normalise.is_none() && r.answers.is_empty()));
}
