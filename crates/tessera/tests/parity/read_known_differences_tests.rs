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
fn the_checked_in_list_holds_the_tables_rows_with_1_and_5_normalised() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/parity/known-differences.tsv"
    ));
    let rows = read_known_differences(&text.unwrap()).unwrap();
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, ["1", "2", "3", "4", "5", "6", "15", "16"]);
    assert_eq!(
        rows[0].normalise,
        Some(("tessera ".into(), "codegraph ".into()))
    );
    assert_eq!(
        rows[4].normalise,
        Some(("tessera.db".into(), "codegraph.db".into()))
    );
    let listed = [&rows[1], &rows[2], &rows[3], &rows[5], &rows[6], &rows[7]];
    assert!(listed
        .iter()
        .all(|r| r.normalise.is_none() && r.answers.is_empty()));
}
