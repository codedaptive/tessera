//! The FTS5 port (`tokenize::fts_tokens`, `rank::fts5_bm25`) against a real FTS5 table built as the fork builds
//! `nodes_fts`: the same token streams (text and position, every column of every row; one sweep puts every code
//! point of the planes SQLite's tables describe through the tokenizer, and samples the rest), the same matched rows
//! and the same bm25 values (bit for bit on arm64, else within 1e-9) for the fork's `"term"* OR ...` queries over
//! a seeded random corpus. R4 of the design note (a query term with no tokens) is probed here too.

use ::search::search::query::fts_phrases;
use ::search::search::rank::fts5_bm25;
use ::search::search::rank::phrase_column_instances;
use ::search::search::rank::Fts5CorpusStats;
use ::search::search::rank::Fts5PhraseInRow;
use ::search::search::rank::FORK_BM25_WEIGHTS;
use ::search::search::tokenize::fts_tokens;
use ::search::search::tokenize::FtsToken;

use crate::fts5_oracle_corpus::{random_queries, random_rows, FIXED_QUERIES};
use crate::fts5_oracle_table::{OracleRow, OracleTable, COLUMNS};

/// Each column of `row` through the port's tokenizer (NULL has no tokens).
fn port_tokens(row: &OracleRow) -> Vec<Vec<FtsToken>> {
    row.iter()
        .map(|c| c.as_deref().map(fts_tokens).unwrap_or_default())
        .collect()
}

/// Assert the port tokenizes every column of every row to exactly what FTS5 indexed.
fn assert_token_streams_match(rows: &[OracleRow], table: &OracleTable) {
    let sqlite = table.tokens();
    for (i, row) in rows.iter().enumerate() {
        let rowid = i as i64 + 1;
        let theirs = sqlite
            .get(&rowid)
            .cloned()
            .unwrap_or_else(|| vec![Vec::new(); 5]);
        for (c, ours) in port_tokens(row).iter().enumerate() {
            let ours: Vec<&[u8]> = ours.iter().map(|t| t.text.as_bytes()).collect();
            let theirs: Vec<&[u8]> = theirs[c].iter().map(Vec::as_slice).collect();
            if ours != theirs {
                let at = ours
                    .iter()
                    .zip(&theirs)
                    .position(|(a, b)| a != b)
                    .unwrap_or(ours.len().min(theirs.len()));
                panic!(
                    "row {rowid} column {}: {} port tokens, {} FTS5 tokens; first difference at position {at}: \
                     port {:?}, FTS5 {:?}",
                    COLUMNS[c],
                    ours.len(),
                    theirs.len(),
                    ours.get(at).map(|t| String::from_utf8_lossy(t).into_owned()),
                    theirs.get(at).map(|t| String::from_utf8_lossy(t).into_owned()),
                );
            }
        }
    }
}

/// The rows the port matches for the fork's query `terms` and their bm25, sorted by rowid, computed from the
/// port's tokens and corpus statistics only.
fn port_bm25(tokens: &[Vec<Vec<FtsToken>>], terms: &[String]) -> Vec<(i64, f64)> {
    let corpus = Fts5CorpusStats {
        rows: tokens.len() as i64,
        tokens: tokens.iter().flatten().map(|c| c.len() as i64).sum(),
    };
    let phrases: Vec<Vec<FtsToken>> = terms.iter().map(|t| fts_tokens(t)).collect();
    let instances: Vec<Vec<Vec<u32>>> = tokens
        .iter()
        .map(|cols| {
            phrases
                .iter()
                .map(|p| phrase_column_instances(cols, p, true))
                .collect()
        })
        .collect();
    let hits = |row: &Vec<Vec<u32>>, p: usize| row[p].iter().any(|&n| n > 0);
    let rows_matching: Vec<i64> = (0..phrases.len())
        .map(|p| instances.iter().filter(|row| hits(row, p)).count() as i64)
        .collect();
    let mut out = Vec::new();
    for (i, row) in instances.iter().enumerate() {
        if !(0..phrases.len()).any(|p| hits(row, p)) {
            continue;
        }
        let in_row: Vec<Fts5PhraseInRow> = (0..phrases.len())
            .map(|p| Fts5PhraseInRow {
                rows_matching: rows_matching[p],
                column_instances: row[p].clone(),
            })
            .collect();
        let row_tokens: i64 = tokens[i].iter().map(|c| c.len() as i64).sum();
        out.push((
            i as i64 + 1,
            fts5_bm25(&corpus, &in_row, row_tokens, &FORK_BM25_WEIGHTS),
        ));
    }
    out
}

/// The fork's FTS5 MATCH expression for `terms` (queries.ts searchNodesFTS).
fn match_expr(terms: &[String]) -> String {
    terms
        .iter()
        .map(|t| format!("\"{t}\"*"))
        .collect::<Vec<_>>()
        .join(" OR ")
}

fn row(id: &str, name: &str, docstring: Option<&str>) -> OracleRow {
    [
        Some(id.into()),
        Some(name.into()),
        Some(name.into()),
        docstring.map(Into::into),
        None,
    ]
}

#[test]
fn links_sqlite_3_39_4() {
    // The oracle is the SQLite every Tessera crate links: PersistenceKit's rusqlite turns on libsqlite3-sys's
    // `bundled-sqlcipher`, so it is SQLCipher 4.5.3's amalgamation, SQLite 3.39.4 (the design note's earlier probe
    // was on 3.54). Its FTS5 tokenizer, unicode tables and bm25 are the same code as SQLite 3.45.0's. A different
    // version here means comparing fts5_unicode2.c, fts5_tokenize.c and fts5_aux.c against the port again.
    assert_eq!(OracleTable::new(&[]).sqlite_version(), "3.39.4");
}

#[test]
fn code_points_tokenize_as_fts5_does() {
    // slow: about 330k code points, each tokenized at a token's start and in its middle, through FTS5 built without
    // optimisation in the test profile; this sweep is what proves the category and fold tables.
    // Planes 0-2, 14 and 15 in full: SQLite's tables hold runs there. Planes 3-13 and 16 are sampled every 0x101:
    // the tables give them no runs (category 0, no fold), so every code point there takes the same path.
    let code_points: Vec<char> = (1..0x30000)
        .chain(0xE0000..0x100000)
        .chain((0x30000..0xE0000).step_by(0x101))
        .chain((0x100000..0x110000).step_by(0x101))
        .filter_map(char::from_u32)
        .collect();
    let rows: Vec<OracleRow> = code_points
        .chunks(256)
        .enumerate()
        .map(|(i, chunk)| {
            let text: String = chunk.iter().map(|c| format!("{c}q q{c}q ")).collect();
            [
                Some(format!("file:{i}")),
                Some(text),
                Some(String::new()),
                None,
                None,
            ]
        })
        .collect();
    assert_token_streams_match(&rows, &OracleTable::new(&rows));
}

#[test]
fn random_corpus_token_streams_match_fts5() {
    let rows = random_rows(0x5EED_F75, 400);
    assert_token_streams_match(&rows, &OracleTable::new(&rows));
}

#[test]
fn random_queries_match_the_same_rows_with_the_same_bm25() {
    let rows = random_rows(0x5EED_F75, 400);
    let table = OracleTable::new(&rows);
    let tokens: Vec<_> = rows.iter().map(port_tokens).collect();
    let queries: Vec<String> = FIXED_QUERIES
        .iter()
        .map(|q| q.to_string())
        .chain(random_queries(0xB25, &rows, 200))
        .collect();
    let mut compared = 0;
    let mut matched_rows = 0;
    for query in &queries {
        let terms = fts_phrases(query);
        if terms.is_empty() {
            // The fork runs no FTS query for these (searchNodesFTS returns []).
            continue;
        }
        let expr = match_expr(&terms);
        let sqlite = table
            .bm25(&expr)
            .unwrap_or_else(|e| panic!("FTS5 rejected {expr:?}: {e}"));
        let port = port_bm25(&tokens, &terms);
        let ids = |rows: &[(i64, f64)]| rows.iter().map(|r| r.0).collect::<Vec<_>>();
        assert_eq!(
            ids(&port),
            ids(&sqlite),
            "matched rows for {query:?} ({expr})"
        );
        // The order asks for 1e-9. On arm64 the port fuses the multiply-adds the C build fuses, so it is held to
        // the same bits there; elsewhere that is unverified and 1e-9 is the bar.
        for ((id, ours), (_, theirs)) in port.iter().zip(&sqlite) {
            if cfg!(target_arch = "aarch64") {
                assert_eq!(
                    ours.to_bits(),
                    theirs.to_bits(),
                    "bm25 of row {id} for {query:?}: port {ours}, FTS5 {theirs}"
                );
            } else {
                assert!(
                    (ours - theirs).abs() <= 1e-9,
                    "bm25 of row {id} for {query:?}: port {ours}, FTS5 {theirs}"
                );
            }
        }
        compared += 1;
        matched_rows += sqlite.len();
    }
    // Guard against a corpus or query generator that stops exercising anything.
    assert!(compared >= 200, "only {compared} queries reached FTS5");
    assert!(
        matched_rows >= 2000,
        "only {matched_rows} matched rows compared"
    );
}

#[test]
fn r4_a_term_without_tokens_matches_nothing_and_raises_no_error() {
    let rows = [
        row("function:00", "alpha", Some("alpha -> beta")),
        row("function:01", "beta", Some("a - b")),
        row("function:02", "gamma", None),
    ];
    let table = OracleTable::new(&rows);
    // The fork keeps `->` and `-` as terms (fts_phrases), so FTS5 sees these expressions.
    assert_eq!(fts_phrases("->"), ["->"]);
    assert_eq!(table.bm25(&match_expr(&fts_phrases("->"))), Ok(vec![]));
    assert_eq!(table.bm25(&match_expr(&fts_phrases("-"))), Ok(vec![]));
    // Beside other terms such a phrase adds no rows and no score.
    let with = table
        .bm25(&match_expr(&fts_phrases("alpha -> beta")))
        .expect("no error");
    let without = table
        .bm25(&match_expr(&fts_phrases("alpha beta")))
        .expect("no error");
    assert_eq!(with, without);
    assert_eq!(with.len(), 2);
    let tokens: Vec<_> = rows.iter().map(port_tokens).collect();
    assert_eq!(port_bm25(&tokens, &fts_phrases("alpha -> beta")), with);
}
