//! Reading the R-1 list, and the checked-in list carrying Orc-Tessera's rows.
use crate::known_difference::KnownDifference;
use crate::read_known_differences::read_known_differences;

fn row(handling: &str) -> String {
    format!("7\t{handling}\twhere\twhat\twhy\tsource\n")
}

#[test]
fn zut_an_answers_row_is_read_with_its_patterns() {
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
fn zut_a_normalise_row_reads_its_mapping_with_spaces_spelled_out() {
    let got = read_known_differences(&row("normalise:tessera\\s=>codegraph\\s")).unwrap();
    assert_eq!(
        got[0].normalise,
        Some(("tessera ".into(), "codegraph ".into()))
    );
    assert!(got[0].answers.is_empty());
}

#[test]
fn zut_answers_dash_names_no_answer() {
    assert!(read_known_differences(&row("answers:-")).unwrap()[0]
        .answers
        .is_empty());
}

#[test]
fn zut_malformed_rows_are_errors_naming_their_line() {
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
fn zit_the_checked_in_list_has_corpus_answers_and_rows_1_5_10_and_18_normalised() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/parity/known-differences.tsv"
    ));
    let rows = read_known_differences(&text.unwrap()).unwrap();
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "1", "1", "2", "3", "4", "5", "6", "10", "10", "10", "11", "15", "16", "18", "19", "20"
        ]
    );
    assert_eq!(
        rows[0].normalise,
        Some(("tessera ".into(), "codegraph ".into()))
    );
    assert_eq!(
        rows[1].normalise,
        Some(("\\<ts ".into(), "codegraph ".into()))
    );
    assert_eq!(
        rows[5].normalise,
        Some(("tessera.db".into(), "codegraph.db".into()))
    );
    assert_eq!(rows[3].normalise, None);
    assert_eq!(
        rows[3].answers,
        [
            "files/queuekit-flat@corpus",
            "files/queuekit-grouped@corpus",
            "files/queuekit-json@corpus"
        ]
    );
    assert_eq!(
        rows[7].normalise,
        Some((
            "**Backend:** PersistenceKit (SQLite) — full WAL + search sidecar".into(),
            "**Backend:** node:sqlite (Node built-in) — full WAL + FTS5".into(),
        ))
    );
    assert!(rows[7].answers.is_empty());
    assert_eq!(
        rows[8].normalise,
        Some((
            "Backend:   PersistenceKit (SQLite) — full WAL + search sidecar".into(),
            "Backend:   node:sqlite — built-in (full WAL)".into(),
        ))
    );
    assert!(rows[8].answers.is_empty());
    assert_eq!(
        rows[9].normalise,
        Some((
            "\"backend\":\"PersistenceKit (SQLite) — full WAL + search sidecar\"".into(),
            "\"backend\":\"node-sqlite\"".into(),
        ))
    );
    assert!(rows[9].answers.is_empty());
    assert_eq!(rows[10].normalise, None);
    assert_eq!(rows[10].answers, ["implementations/embedding-provider@corpus"]);
    assert_eq!(
        rows[13].normalise,
        Some(("v0.1.0 (extraction ".into(), "v1.6.2 (extraction ".into()))
    );
    assert!(rows[13].answers.is_empty());
    let listed = [&rows[2], &rows[4], &rows[6], &rows[11], &rows[12]];
    assert!(listed
        .iter()
        .all(|r| r.normalise.is_none() && r.answers.is_empty()));
}

#[test]
fn zit_row_18_tracks_the_workspace_version() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/parity/known-differences.tsv"
    ))
    .unwrap();
    let rows = read_known_differences(&text).unwrap();
    let mapping = rows
        .iter()
        .find(|row| row.id == "18")
        .and_then(|row| row.normalise.as_ref());
    assert_eq!(
        mapping,
        Some(&(
            format!("v{} (extraction ", env!("CARGO_PKG_VERSION")),
            "v1.6.2 (extraction ".to_string(),
        ))
    );
}
