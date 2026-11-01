//! `OracleTable`: the fork's `nodes` + `nodes_fts` (schema.sql: external content, default unicode61 tokenizer, the
//! insert trigger) in an in-memory SQLite, the oracle the FTS5 port is checked against.

use std::collections::HashMap;

use rusqlite::{params, Connection};

/// One node's FTS columns in `nodes_fts` order: id, name, qualified_name, docstring, signature. `None` is SQL NULL.
pub type OracleRow = [Option<String>; 5];

/// The `nodes_fts` column names, in order.
pub const COLUMNS: [&str; 5] = ["id", "name", "qualified_name", "docstring", "signature"];

/// An in-memory database holding the fork's FTS table over the given rows (rowid = 1 + index).
pub struct OracleTable {
    conn: Connection,
}

impl OracleTable {
    /// Create the tables as the fork's schema does and insert `rows` through the trigger.
    pub fn new(rows: &[OracleRow]) -> OracleTable {
        let conn = Connection::open_in_memory().expect("open sqlite");
        conn.execute_batch(
            "CREATE TABLE nodes (id TEXT PRIMARY KEY, name TEXT NOT NULL, qualified_name TEXT NOT NULL,
                                 docstring TEXT, signature TEXT);
             CREATE VIRTUAL TABLE nodes_fts USING fts5(
                 id, name, qualified_name, docstring, signature, content='nodes', content_rowid='rowid');
             CREATE TRIGGER nodes_ai AFTER INSERT ON nodes BEGIN
                 INSERT INTO nodes_fts(rowid, id, name, qualified_name, docstring, signature)
                 VALUES (NEW.rowid, NEW.id, NEW.name, NEW.qualified_name, NEW.docstring, NEW.signature);
             END;
             CREATE VIRTUAL TABLE nodes_vocab USING fts5vocab('nodes_fts', 'instance');",
        )
        .expect("create the fork's tables");
        let tx = conn.unchecked_transaction().expect("begin");
        {
            let mut insert = tx
                .prepare("INSERT INTO nodes (rowid, id, name, qualified_name, docstring, signature) VALUES (?1, ?2, ?3, ?4, ?5, ?6)")
                .expect("prepare insert");
            for (i, row) in rows.iter().enumerate() {
                insert
                    .execute(params![
                        i as i64 + 1,
                        row[0],
                        row[1],
                        row[2],
                        row[3],
                        row[4]
                    ])
                    .expect("insert a node");
            }
        }
        tx.commit().expect("commit");
        OracleTable { conn }
    }

    /// `sqlite_version()` of the linked SQLite.
    pub fn sqlite_version(&self) -> String {
        self.conn
            .query_row("SELECT sqlite_version()", [], |r| r.get(0))
            .expect("sqlite_version")
    }

    /// Every token FTS5 indexed, from `fts5vocab` (instance): per rowid, per column, the token bytes in position
    /// order. Asserts the positions run 0, 1, 2, ... with no gaps.
    pub fn tokens(&self) -> HashMap<i64, Vec<Vec<Vec<u8>>>> {
        let mut stmt = self
            .conn
            .prepare("SELECT term, doc, col, offset FROM nodes_vocab")
            .expect("prepare vocab");
        let mut by_row: HashMap<i64, Vec<Vec<(i64, Vec<u8>)>>> = HashMap::new();
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get_ref(0)?.as_bytes()?.to_vec(),
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, i64>(3)?,
                ))
            })
            .expect("read vocab");
        for row in rows {
            let (term, doc, col, offset) = row.expect("vocab row");
            let c = COLUMNS
                .iter()
                .position(|&n| n == col)
                .expect("known column");
            by_row.entry(doc).or_insert_with(|| vec![Vec::new(); 5])[c].push((offset, term));
        }
        by_row
            .into_iter()
            .map(|(doc, cols)| {
                let cols = cols
                    .into_iter()
                    .map(|mut col| {
                        col.sort();
                        for (i, (offset, _)) in col.iter().enumerate() {
                            assert_eq!(*offset, i as i64, "row {doc}: token positions have a gap");
                        }
                        col.into_iter().map(|(_, term)| term).collect()
                    })
                    .collect();
                (doc, cols)
            })
            .collect()
    }

    /// The rows `MATCH expr` returns with `bm25(nodes_fts, 0, 20, 5, 1, 2)`, as the fork's FTS query reads them (no
    /// filters, no limit), sorted by rowid. An FTS5 error comes back as the error text.
    pub fn bm25(&self, expr: &str) -> Result<Vec<(i64, f64)>, String> {
        let run = || -> rusqlite::Result<Vec<(i64, f64)>> {
            let mut stmt = self.conn.prepare(
                "SELECT nodes_fts.rowid, bm25(nodes_fts, 0, 20, 5, 1, 2) FROM nodes_fts WHERE nodes_fts MATCH ?1",
            )?;
            let rows = stmt.query_map([expr], |r| Ok((r.get(0)?, r.get(1)?)))?;
            rows.collect()
        };
        let mut rows = run().map_err(|e| e.to_string())?;
        rows.sort_by_key(|r| r.0);
        Ok(rows)
    }
    /// The fork's FTS query as `searchNodesFTS` runs it without filters (`... ORDER BY score LIMIT ? OFFSET ?`):
    /// each row's node id and `bm25(nodes_fts, 0, 20, 5, 1, 2)`, in SQLite's order. An FTS5 error comes back as its
    /// text.
    pub fn fork_fts(
        &self,
        expr: &str,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<(String, f64)>, String> {
        let run = || -> rusqlite::Result<Vec<(String, f64)>> {
            let mut stmt = self.conn.prepare(
                "SELECT nodes.id, bm25(nodes_fts, 0, 20, 5, 1, 2) as score FROM nodes_fts \
                 CROSS JOIN nodes ON nodes.rowid = nodes_fts.rowid WHERE nodes_fts MATCH ?1 \
                 ORDER BY score LIMIT ?2 OFFSET ?3",
            )?;
            let rows = stmt.query_map(params![expr, limit as i64, offset as i64], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })?;
            rows.collect()
        };
        run().map_err(|e| e.to_string())
    }

    /// The fork's LIKE query as `searchNodesLike` runs it without filters: each row's node id and grade, in SQLite's
    /// order (`ORDER BY score DESC, length(name) ASC LIMIT ? OFFSET ?`).
    pub fn fork_like(&self, query: &str, limit: usize, offset: usize) -> Vec<(String, f64)> {
        let (exact, starts, contains) =
            (query.to_string(), format!("{query}%"), format!("%{query}%"));
        let mut stmt = self
            .conn
            .prepare(
                "SELECT nodes.id, CASE WHEN name = ?1 THEN 1.0 WHEN name LIKE ?2 THEN 0.9 WHEN name LIKE ?3 THEN 0.8 \
                 WHEN qualified_name LIKE ?3 THEN 0.7 ELSE 0.5 END as score FROM nodes \
                 WHERE (name LIKE ?3 OR qualified_name LIKE ?3 OR name LIKE ?2) \
                 ORDER BY score DESC, length(name) ASC LIMIT ?4 OFFSET ?5",
            )
            .expect("prepare the LIKE query");
        let rows = stmt
            .query_map(
                params![exact, starts, contains, limit as i64, offset as i64],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .expect("run the LIKE query");
        rows.map(|r| r.expect("a LIKE row")).collect()
    }
}
