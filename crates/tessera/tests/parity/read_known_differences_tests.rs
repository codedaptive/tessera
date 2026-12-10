//! The checked-in known-differences list.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::compare_answer_sets::compare_answer_sets;
use crate::normalise_text::normalise_text;
use crate::read_known_differences::read_known_differences;
use crate::side_substitutions::side_substitutions;

#[test]
fn zit_the_checked_in_list_has_expected_answers_and_normalisations() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/parity/known-differences.tsv"
    ));
    let rows = read_known_differences(&text.unwrap()).unwrap();
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            "1", "1", "1", "2", "3", "4", "5", "5", "6", "10", "10", "10", "15", "16", "18",
            "19", "20", "21", "22", "25", "26", "27", "28", "29", "30", "31", "32", "33", "34",
            "35", "36", "37", "37", "37", "37", "37", "38"
        ]
    );
    assert_eq!(rows[36].json_key.as_deref(), Some("saved"));
    assert_eq!((&rows[36].normalise, rows[36].answers.len()), (&None, 0));
    assert_eq!(
        rows[0].normalise,
        Some(("tessera ".into(), "codegraph ".into()))
    );
    assert_eq!(
        rows[1].normalise,
        Some(("\\<ts ".into(), "codegraph ".into()))
    );
    assert_eq!(
        rows[2].normalise,
        Some(("ccting ".into(), "codegraph ".into()))
    );
    assert_eq!(
        rows[6].normalise,
        Some(("tessera.db".into(), "codegraph.db".into()))
    );
    assert_eq!(
        rows[7].normalise,
        Some(("ccting.db".into(), "codegraph.db".into()))
    );
    assert_eq!(rows[4].normalise, None);
    assert_eq!(
        rows[4].answers,
        [
            "files/queuekit-flat@corpus",
            "files/queuekit-grouped@corpus",
            "files/queuekit-json@corpus"
        ]
    );
    assert_eq!(
        rows[9].normalise,
        Some((
            "**Backend:** PersistenceKit (SQLite) — full WAL + search sidecar".into(),
            "**Backend:** node:sqlite (Node built-in) — full WAL + FTS5".into(),
        ))
    );
    assert!(rows[9].answers.is_empty());
    assert_eq!(
        rows[10].normalise,
        Some((
            "Backend:   PersistenceKit (SQLite) — full WAL + search sidecar".into(),
            "Backend:   node:sqlite — built-in (full WAL)".into(),
        ))
    );
    assert!(rows[10].answers.is_empty());
    assert_eq!(
        rows[11].normalise,
        Some((
            "\"backend\":\"PersistenceKit (SQLite) — full WAL + search sidecar\"".into(),
            "\"backend\":\"node-sqlite\"".into(),
        ))
    );
    assert!(rows[11].answers.is_empty());
    assert_eq!(
        rows[14].normalise,
        Some(("v0.2.0 (extraction ".into(), "v1.6.2 (extraction ".into()))
    );
    assert!(rows[14].answers.is_empty());
    assert_eq!(
        rows[17].normalise,
        Some(("**Total edges:** 1060".into(), "**Total edges:** 951".into()))
    );
    assert!(rows[17].answers.is_empty());
    assert_eq!(
        rows[18].normalise,
        Some((r#"\R\n\n> (?:1 reference named "[^\n]*" was not linked to any definition; it may be a caller:\n> - [^\n]+:[0-9]+|[0-9]+ references named "[^\n]*" were not linked to any definition; callers may be among them:(?:(?:\n> - [^\n]+:[0-9]+){5}\n> - … \+[0-9]+ more|(?:\n> - [^\n]+:[0-9]+){2,5}))"#.into(), "".into()))
    );
    assert!(rows[18].answers.is_empty());
    assert!(rows[19].answers.is_empty());
    assert!(rows[20].answers.is_empty());
    assert_eq!(rows[21].normalise, None);
    assert_eq!(rows[21].answers, ["blast/base-json@javascript"]);
    assert_eq!(rows[22].normalise, None);
    assert_eq!(rows[22].answers, ["blast/base-json@typescript"]);
    for (index, pattern) in [
        (23, "status/text@yaml"),
        (24, "status/text@twig"),
        (25, "files/dir-flat@yaml"),
        (26, "files/dir-tree@yaml"),
        (27, "status/text@razor"),
    ] {
        assert_eq!(rows[index].normalise, None, "row {index}");
        assert_eq!(rows[index].answers, [pattern], "row {index}");
    }
    assert_eq!(rows[29].normalise, None);
    assert_eq!(
        rows[29].answers,
        [
            "blast/base@corpus",
            "blast/base-depth1@corpus",
            "blast/base-strict@corpus",
            "blast/base-markdown@corpus"
        ]
    );
    for (index, from, to) in [
        (30, ".ccting/", ".codegraph/"),
        (31, "**Ting Status**", "**CodeGraph Status**"),
        (32, "**Running Ting:**", "**Running CodeGraph:**"),
        (33, "**Index built with:** Ting v", "**Index built with:** CodeGraph v"),
        (34, "an earlier Ting version", "an earlier CodeGraph version"),
        (35, "Ting not initialized", "CodeGraph not initialized"),
    ] {
        assert_eq!(rows[index].normalise, Some((from.into(), to.into())), "row {index}");
        assert!(rows[index].answers.is_empty(), "row {index}");
    }
    let listed = [&rows[3], &rows[5], &rows[8], &rows[12], &rows[13]];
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
            "**Total nodes:** 278\n**Total edges:** 1060\n",
            "**Total nodes:** 278\n**Total edges:** 951\n",
        ),
        (&tessera_subs, "**Total edges:** 952\n", "**Total edges:** 952\n"),
        (&fork_subs, "**Total edges:** 1060\n", "**Total edges:** 1060\n"),
    ] {
        assert_eq!(normalise_text(input, side), expected, "input: {input}");
    }
    let tessera = normalise_text(
        "**Total nodes:** 278\n**Total edges:** 1060\n",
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
fn zit_row_22_unlinked_callers_notes_compare_with_bare_answers() {
    let cases = [
        ("mcp single", "No callers found for \"parse\"\n\n> 1 reference named \"parse\" was not linked to any definition; it may be a caller:\n> - src/a.rs:12\n--- exit 0 ---\n", "No callers found for \"parse\"\n--- exit 0 ---\n", true),
        ("mcp sectioned", concat!("**Callers of run — 2 distinct definitions (narrow with `file`)**\n\n", "### src/a.rs:1\n- (no callers)\n\n### src/b.rs:2\n- (no callers)\n\n", "> 7 references named \"run\" were not linked to any definition; callers may be among them:\n", "> - src/a.rs:12\n> - src/b.rs:23\n> - src/c.rs:34\n> - src/d.rs:45\n> - src/e.rs:56\n> - … +2 more\n--- exit 0 ---\n"), concat!("**Callers of run — 2 distinct definitions (narrow with `file`)**\n\n", "### src/a.rs:1\n- (no callers)\n\n### src/b.rs:2\n- (no callers)\n--- exit 0 ---\n"), true),
        ("mcp single, rule 47 wording and completeness line", "No callers found in the index for \"parse\"\n\n> 1 reference named \"parse\" was not linked to any definition; it may be a caller:\n> - src/a.rs:12\n\nMay be missing edges: 1 unresolved reference named parse\n--- exit 0 ---\n", "No callers found for \"parse\"\n--- exit 0 ---\n", true),
        ("mcp sectioned, rule 47 wording and completeness line", concat!("**Callers of run — 2 distinct definitions (narrow with `file`)**\n\n", "### src/a.rs:1\n- (no callers found in the index)\n\n### src/b.rs:2\n- (no callers found in the index)\n\n", "> 7 references named \"run\" were not linked to any definition; callers may be among them:\n", "> - src/a.rs:12\n> - src/b.rs:23\n> - src/c.rs:34\n> - src/d.rs:45\n> - src/e.rs:56\n> - … +2 more\n\nComplete.\n--- exit 0 ---\n"), concat!("**Callers of run — 2 distinct definitions (narrow with `file`)**\n\n", "### src/a.rs:1\n- (no callers)\n\n### src/b.rs:2\n- (no callers)\n--- exit 0 ---\n"), true),
        ("cli three", "No callers found for \"parse\"\n\n> 3 references named \"parse\" were not linked to any definition; callers may be among them:\n> - src/a.rs:12\n> - src/b.rs:23\n> - src/c.rs:34", "No callers found for \"parse\"", true),
        ("extra line", "No callers found for \"parse\"\n\n> 1 reference named \"parse\" was not linked to any definition; it may be a caller:\n> - src/a.rs:12\nsee also\n--- exit 0 ---\n", "No callers found for \"parse\"\n--- exit 0 ---\n", false),
        ("singular two sites", "No callers found for \"parse\"\n\n> 1 reference named \"parse\" was not linked to any definition; it may be a caller:\n> - src/a.rs:12\n> - src/b.rs:23\n--- exit 0 ---\n", "No callers found for \"parse\"\n--- exit 0 ---\n", false),
        ("plural one site", "No callers found for \"parse\"\n\n> 2 references named \"parse\" were not linked to any definition; callers may be among them:\n> - src/a.rs:12\n--- exit 0 ---\n", "No callers found for \"parse\"\n--- exit 0 ---\n", false),
        ("plural three sites and more", "No callers found for \"parse\"\n\n> 5 references named \"parse\" were not linked to any definition; callers may be among them:\n> - src/a.rs:12\n> - src/b.rs:23\n> - src/c.rs:34\n> - … +2 more\n--- exit 0 ---\n", "No callers found for \"parse\"\n--- exit 0 ---\n", false),
    ];
    let tessera_subs = side_substitutions("", "tessera").unwrap();
    let fork_subs = side_substitutions("", "fork").unwrap();
    let set = |text: String| -> AnswerSet {
        [(AnswerKey::new("callers", "parse"), text)].into_iter().collect()
    };
    let mut failures = Vec::new();
    for (name, tessera, fork, equal) in cases {
        let differences = compare_answer_sets(
            &set(normalise_text(fork, &fork_subs)),
            &set(normalise_text(tessera, &tessera_subs)),
        );
        if differences.is_empty() != equal {
            failures.push((name, differences));
        }
    }
    assert_eq!(failures, vec![]);
}

#[test]
fn zit_rows_18_25_and_26_track_the_workspace_version() {
    let text = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/parity/known-differences.tsv"
    ))
    .unwrap();
    let rows = read_known_differences(&text).unwrap();
    // Bridge: the zone's workspace is 0.1.0 until the 0.2.0 batch lands; the rows map 0.2.0.
    // The 0.2.0 follow-up drops this match.
    let ver = match env!("CARGO_PKG_VERSION") {
        "0.1.0" => "0.2.0",
        v => v,
    };
    let cases = [
        ("18", format!("v{} (extraction ", ver), "v1.6.2 (extraction "),
        ("25", format!("\"version\":\"{}\"", ver), "\"version\":\"1.6.2\""),
        ("26", format!("\"builtWithVersion\":\"{}\"", ver), "\"builtWithVersion\":\"1.6.2\""),
    ];
    let mut failures = Vec::new();
    for (id, from, to) in cases {
        let mapping = rows.iter().find(|row| row.id == id).and_then(|row| row.normalise.as_ref());
        let expected = (from, to.to_string());
        if mapping != Some(&expected) {
            failures.push((id, mapping.cloned(), expected));
        }
    }
    assert_eq!(failures, vec![]);
}

#[test]
fn zit_status_json_versions_normalise_and_counts_still_differ() {
    let tessera_subs = side_substitutions("", "tessera").unwrap();
    let fork_subs = side_substitutions("", "fork").unwrap();
    // Bridge: the zone's workspace is 0.1.0 until the 0.2.0 batch lands; the rows map 0.2.0.
    // The 0.2.0 follow-up drops this match.
    let ver = match env!("CARGO_PKG_VERSION") {
        "0.1.0" => "0.2.0",
        v => v,
    };
    let tessera = format!(r#"{{"initialized":true,"version":"{ver}","nodeCount":10,"index":{{"builtWithVersion":"{ver}","builtWithExtractionVersion":28}}}}"#);
    let different_count = format!(r#"{{"initialized":true,"version":"{ver}","nodeCount":11,"index":{{"builtWithVersion":"{ver}","builtWithExtractionVersion":28}}}}"#);
    let fork = r#"{"initialized":true,"version":"1.6.2","nodeCount":10,"index":{"builtWithVersion":"1.6.2","builtWithExtractionVersion":28}}"#;
    let fork_old_version = concat!(r#"{"version":"0.1.0"}"#, "\n");
    assert_eq!(normalise_text(fork_old_version, &fork_subs), fork_old_version);
    let set = |text: String| -> AnswerSet {
        [(AnswerKey::new("status", "json"), text)].into_iter().collect()
    };
    let mut failures = Vec::new();
    for (name, input, equal) in [
        ("versions", &tessera, true),
        ("different count", &different_count, false),
    ] {
        let differences = compare_answer_sets(
            &set(normalise_text(fork, &fork_subs)),
            &set(normalise_text(input, &tessera_subs)),
        );
        if differences.is_empty() != equal {
            failures.push((name, differences));
        }
    }
    assert_eq!(failures, vec![]);
}
