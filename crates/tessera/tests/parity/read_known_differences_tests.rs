//! The checked-in R-1 list carrying Orc-Tessera's rows.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::compare_answer_sets::compare_answer_sets;
use crate::normalise_text::normalise_text;
use crate::read_known_differences::read_known_differences;
use crate::side_substitutions::side_substitutions;

#[test]
fn zit_the_checked_in_list_has_corpus_answers_and_rows_1_5_10_18_and_21_normalised() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/parity/known-differences.tsv"
    ));
    let rows = read_known_differences(&text.unwrap()).unwrap();
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "1", "1", "2", "3", "4", "5", "6", "10", "10", "10", "11", "15", "16", "18", "19",
            "20", "21", "23"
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
    assert_eq!(
        rows[16].normalise,
        Some(("**Total edges:** 1059".into(), "**Total edges:** 951".into()))
    );
    assert!(rows[16].answers.is_empty());
    assert_eq!(rows[17].normalise, None);
    assert_eq!(
        rows[17].answers,
        [
            "grep/type@rust",
            "grep/type-strict@rust",
            "impact/type-depth1@rust",
            "suspects/top10@rust",
            "suspects/top5-json@rust",
        ]
    );
    let listed = [&rows[2], &rows[4], &rows[6], &rows[11], &rows[12]];
    assert!(listed
        .iter()
        .all(|r| r.normalise.is_none() && r.answers.is_empty()));
}

#[test]
fn zit_rust_status_edge_total_normalises_only_on_tesseras_side() {
    let tessera_subs = side_substitutions("", "tessera").unwrap();
    let fork_subs = side_substitutions("", "fork").unwrap();
    for (side, input, expected) in [
        (
            &tessera_subs,
            "**Total nodes:** 278\n**Total edges:** 1059\n",
            "**Total nodes:** 278\n**Total edges:** 951\n",
        ),
        (&tessera_subs, "**Total edges:** 952\n", "**Total edges:** 952\n"),
        (&fork_subs, "**Total edges:** 1059\n", "**Total edges:** 1059\n"),
    ] {
        assert_eq!(normalise_text(input, side), expected, "input: {input}");
    }
    let tessera = normalise_text(
        "**Total nodes:** 278\n**Total edges:** 1059\n",
        &tessera_subs,
    );
    let fork = normalise_text(
        "**Total nodes:** 278\n**Total edges:** 951\n",
        &fork_subs,
    );
    let set = |text: &str| -> AnswerSet {
        [(AnswerKey::new("status", "text"), text.to_string())]
            .into_iter()
            .collect()
    };
    assert_eq!(
        compare_answer_sets(
            &set(&fork),
            &set(&tessera),
        ),
        vec![]
    );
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
