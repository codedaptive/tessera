//! Rows 1, 5, 10, 18, 21, 22, 25 and 26 normalise Tessera answers to the fork's.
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
fn zit_checked_in_normalise_rows_give_twelve_mappings_in_order_row_26() {
    assert_eq!(
        checked_in_mappings(),
        vec![
            ("tessera ".to_string(), "codegraph ".to_string()),
            ("\\<ts ".to_string(), "codegraph ".to_string()),
            ("ccting ".to_string(), "codegraph ".to_string()),
            ("tessera.db".to_string(), "codegraph.db".to_string()),
            (
                "**Backend:** PersistenceKit (SQLite) — full WAL + search sidecar".to_string(),
                "**Backend:** node:sqlite (Node built-in) — full WAL + FTS5".to_string(),
            ),
            (
                "Backend:   PersistenceKit (SQLite) — full WAL + search sidecar".to_string(),
                "Backend:   node:sqlite — built-in (full WAL)".to_string(),
            ),
            (
                "\"backend\":\"PersistenceKit (SQLite) — full WAL + search sidecar\"".to_string(),
                "\"backend\":\"node-sqlite\"".to_string(),
            ),
            (
                "v0.1.0 (extraction ".to_string(),
                "v1.6.2 (extraction ".to_string(),
            ),
            (
                "**Total edges:** 1060".to_string(),
                "**Total edges:** 951".to_string(),
            ),
            (
                r#"\R\n\n> (?:1 reference named "[^\n]*" was not linked to any definition; it may be a caller:\n> - [^\n]+:[0-9]+|[0-9]+ references named "[^\n]*" were not linked to any definition; callers may be among them:(?:(?:\n> - [^\n]+:[0-9]+){5}\n> - … \+[0-9]+ more|(?:\n> - [^\n]+:[0-9]+){2,5}))"#.to_string(),
                "".to_string(),
            ),
            (
                "\"version\":\"0.1.0\"".to_string(),
                "\"version\":\"1.6.2\"".to_string(),
            ),
            (
                "\"builtWithVersion\":\"0.1.0\"".to_string(),
                "\"builtWithVersion\":\"1.6.2\"".to_string(),
            )
        ]
    );
}

#[test]
fn an_answer_differing_only_in_rows_1_5_and_10_compares_equal_after_normalising() {
    let mut subs = vec![("/w/run".to_string(), "<RUN>".to_string())];
    subs.extend(checked_in_mappings());
    let fork = "Index: <RUN>/repo/.codegraph/codegraph.db\nRun `codegraph sync` to update.\n**Backend:** node:sqlite (Node built-in) — full WAL + FTS5\n";
    let tessera = normalise_text(
        "Index: /w/run/repo/.codegraph/tessera.db\nRun `tessera sync` to update.\n**Backend:** PersistenceKit (SQLite) — full WAL + search sidecar\n",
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
fn cli_status_text_normalises_sidecar_backend_but_not_no_sidecar() {
    let subs = checked_in_mappings();
    let fork = "  Backend:   node:sqlite — built-in (full WAL)\n";
    assert_ne!(
        normalise_text("  Backend:   PersistenceKit (SQLite) — full WAL, no search sidecar (LIKE and fuzzy search only)", &subs),
        fork
    );
    assert_eq!(
        normalise_text("  Backend:   PersistenceKit (SQLite) — full WAL + search sidecar", &subs),
        fork
    );
}

#[test]
fn cli_status_json_normalises_sidecar_backend_but_not_no_sidecar() {
    let subs = checked_in_mappings();
    let fork = concat!(r#"{"backend":"node-sqlite","journalMode":"wal"}"#, "\n");
    assert_ne!(
        normalise_text(r#"{"backend":"PersistenceKit (SQLite) — full WAL, no search sidecar (LIKE and fuzzy search only)","journalMode":"wal"}"#, &subs),
        fork
    );
    assert_eq!(
        normalise_text(r#"{"backend":"PersistenceKit (SQLite) — full WAL + search sidecar","journalMode":"wal"}"#, &subs),
        fork
    );
}

#[test]
fn status_versions_normalise_without_hiding_extraction_or_bare_versions() {
    let subs = checked_in_mappings();
    let set = |text: &str| -> AnswerSet {
        [(AnswerKey::new("status", "text"), text.to_string())]
            .into_iter()
            .collect()
    };
    assert_eq!(
        normalise_text("serverInfo v0.1.0\n", &subs),
        "serverInfo v0.1.0\n"
    );
    let fork = "**Index built with:** CodeGraph v1.6.2 (extraction 28)\n**Running CodeGraph:** v1.6.2 (extraction 28)\n";
    let tessera = normalise_text(
        "**Index built with:** CodeGraph v0.1.0 (extraction 28)\n**Running CodeGraph:** v0.1.0 (extraction 28)\n",
        &subs,
    );
    assert_eq!(
        tessera,
        "**Index built with:** CodeGraph v1.6.2 (extraction 28)\n**Running CodeGraph:** v1.6.2 (extraction 28)\n"
    );
    assert_eq!(compare_answer_sets(&set(fork), &set(&tessera)), vec![]);

    let older = normalise_text(
        "**Index built with:** CodeGraph v0.1.0 (extraction 27)\n**Running CodeGraph:** v0.1.0 (extraction 27)\n",
        &subs,
    );
    assert_eq!(
        older,
        "**Index built with:** CodeGraph v1.6.2 (extraction 27)\n**Running CodeGraph:** v1.6.2 (extraction 27)\n"
    );
    assert_ne!(compare_answer_sets(&set(fork), &set(&older)), vec![]);
}

#[test]
fn any_other_tessera_spelling_still_differs() {
    let subs = checked_in_mappings();
    let tessera = normalise_text("Run `tessera-sync` now.\n", &subs);
    assert_eq!(tessera, "Run `tessera-sync` now.\n");
}
