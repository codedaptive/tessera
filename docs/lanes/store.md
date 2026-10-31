# docs/lanes/store.md (draft for the orchestrator to place)

## Purpose
`src/store` is CodeGraph's SQLite index as data and pure code. It holds:
- the schema text and its version;
- the migrations from older versions, and the rule for which run;
- the tails a failed unresolved reference is parked under;
- the mapping between the `crate::shared` types and column values.

It follows the fork's `src/db/schema.sql`, `migrations.ts`, `reference-tail.ts` and the row conventions of
`queries.ts`, pinned at f2b04c92. Nothing in it opens a database yet. Queries, the connection, FTS and writing are
later features.

## Boundary
- **Owns:** `src/store/`, `tests/store/`.
- **Uses:** `crate::shared` (`Node`, `Edge`, `FileRecord`, `UnresolvedReference`, `ExtractionError` and their enums),
  unchanged.
- **Crates:** `serde` and `serde_json` (`preserve_order`), plus `sha2` in tests only. `regex` is not used. No SQLite
  crate is in the crate yet; which one is Bob's decision (see the PersistenceKit fit finding).

## Public surface
- `store::schema`:
  - `SCHEMA_SQL`: the fork's `schema.sql` byte for byte, from `schema/schema.sql`.
  - `SCHEMA_VERSION` (16).
  - `MIGRATIONS`: v2 to v16, in order.
  - `Migration { version, description, steps }`.
  - `MigrationStep::{Sql, AddColumnIfMissing, RewriteTails}`.
  - `TailRewrite { update_sql, select_sql, reference_kind, only_when_changed }` and `TailRewrite::new_tail`.
  - `pending_migrations(recorded_version)`.
  - `SchemaVersionsSql::{CURRENT_VERSION, RECORD_MIGRATION, RECORD_INITIAL, INITIAL_DESCRIPTION}`.
- `store::reference_tail`: `reference_name_tail(name, kind)`, `module_tail(path)`, `MEMBER_TAIL_SQL`,
  `MODULE_PARKED_SQL`.
- `store::row`:
  - `SqlValue::{Null, Integer, Real, Text}`.
  - `ColumnSource`, a row by column name, implemented for `[(&str, SqlValue)]`.
  - `RowError`.
  - `node_to_columns` / `node_from_row`, `edge_to_columns` / `edge_from_row`, `file_record_to_columns` /
    `file_record_from_row`, `unresolved_reference_to_columns` / `unresolved_reference_from_row`.
  - `*_to_columns` return `Result<Vec<(&'static str, SqlValue)>, RowError>`, in the fork's insert column order.

## Internal map
- `schema/`:
  - `schema.sql` and `schema_sql.rs`;
  - `migration_versions/v2.rs` to `v16.rs`, one migration each, generated from the fork's source; each
    `v*_tests.rs` checks SHA-256 against the fork, through the test-only `fork_hash.rs`;
  - `migrations.rs`, the ordered list;
  - `pending_migrations.rs`;
  - `tail_rewrite*.rs`.
- `reference_tail/`: `reference_name_tail.rs`, a port of `referenceNameTail` with plain matching for its three
  regexes; `module_tail.rs`; `path_stem.rs`, private, shared by both.
- `row/`:
  - `read/` and `write/`: one column convention per file, visible only inside `row`;
  - one file per mapping function.

## Invariants
- `SCHEMA_SQL` equals the fork's blob 944e5ffc (SHA-256 c204a9a9…, 11,730 bytes). Every migration SQL text and
  description is byte-identical to the string the fork passes to `db.exec` or `db.prepare`, so `sqlite_master` holds
  the same text.
- The recorded version lives in `schema_versions`, never in `PRAGMA user_version`.
  - `pending_migrations(v)` is every migration whose version is above `v`, ascending, with no upper bound. It reads
    0 when the table is absent or empty.
  - A new database runs `SCHEMA_SQL`, then `RECORD_INITIAL` with `SCHEMA_VERSION`.
  - A writer migrates when its recorded version is below `SCHEMA_VERSION`, one transaction per migration with
    `RECORD_MIGRATION`.
  - A read-only opener never migrates.
- `AddColumnIfMissing` runs its `ALTER` only when `PRAGMA table_info` lacks the column.
- `TailRewrite` selects `id, reference_name[, reference_kind][, name_tail]` in that order. v12 writes every row;
  v13 and v14 write only changed tails. Replaying a rewrite changes nothing.
- Rows are looked up by column name, never position: a migrated `nodes` table has `return_type` last.
- The write conventions:
  - a flag is written `Some(true)` as 1, anything else as 0;
  - an absent optional is NULL;
  - an empty string is kept;
  - JSON is compact and keeps its key order;
  - an empty list is `[]`;
  - in `unresolved_refs`, a missing file is written `''` and a missing language `'unknown'`;
  - `id`, `status` and `name_tail` are left to the defaults.
- The read conventions:
  - a flag is `Some(value == 1)`, so it is never `None`;
  - NULL is `None`;
  - JSON that is NULL, empty, malformed or of the wrong shape is `None`;
  - a `files` row without `generated` reads it as `Some(false)`;
  - `row_id` comes from `id` when it was selected.
- Departures from the fork, each an error where the fork casts:
  - unknown enum text is `RowError::UnknownValue`;
  - a wrong storage class or NULL in a required column is `RowError::WrongType`;
  - an integer the field cannot hold is `RowError::OutOfRange`;
  - a file size above `i64::MAX` is written as `i64::MAX`.

## Dependencies
- **In:** `crate::shared`.
- **Out:** nothing in the crate uses `store` yet.

## Validation
- `make zone-test-one DIR=src/store` (106 tests at 2b2ed19)
- `make check`
- `make zone-test-status`

## Doc drift (things the next store feature must carry)
- The fork's `insertNode` skips a node with an empty id, kind, name, file path or language. `node_to_columns`
  does not, so the insert layer must.
- An unknown enum value is an error, so one bad row fails a whole read unless the query layer skips or reports it.
- The fork runs the FTS5 section of `schema.sql` on its own (from the "Full-text search index" marker to the end of
  the `nodes_au` trigger), so that a SQLite without FTS5 still gets every other table. The store's initializer must
  do the same split.
- `importPathKeys` and `moduleReferenceKeys` (`reference-tail.ts`) are sync's retry keys and are not ported yet.
- The mission says the store is "built on PersistenceKit". See
  `workcrews/store/ledger/reports/persistencekit-fit.md`: Bob's decision is pending.
