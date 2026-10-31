# docs/lanes/store.md (draft for the orchestrator to place; replaces the store-schema draft)

## Purpose
`src/store` is Tessera's index database, its own format on PersistenceKit (rulings R-2, R-3). It holds:
- the format: tables and indexes as a Kit `SchemaDeclaration`, its kit id and version;
- `Store`: opening the index as the one writer (the builder) or as a reader (the server), batched writes in one
  transaction, the lookups other lanes need, deleting a file's rows for a sync, parking failed references, counts;
- where the index file is (`<project>/.codegraph/tessera.db`, `CODEGRAPH_DIR`, the WSL rule) and how it is
  discarded;
- the mapping between `crate::shared` types and column values, and the tails failed references are parked under.

Design and Kit evidence: `workcrews/store/ledger/reports/store-core-design.md` (with the measurement).

## Boundary
- **Owns:** `src/store/`, `tests/store/`.
- **Uses:** `crate::shared` unchanged; `persistence-kit` (path dependency, v1.1.0). No other SQLite crate, no raw SQL.
- **Not here:** traversal algorithms and text search (tools lane; CorpusKit for search), the builder queue (sync).

## Public surface
- `store::Store`:
  - `open_writer(path)`: creates the file and its folder if missing, runs the Kit's `open` (tables, indexes,
    migrations, version).
  - `open_reader(path)`: a missing file is `NoIndex`; never calls the Kit's `open`; checks the recorded version.
  - `close()`, `path()`, `schema_version()`.
- Writes (writer only, else `StoreError::ReadOnly`):
  - `write_batch(&StoreBatch { nodes, edges, references, files }) -> BatchReport`: one transaction.
  - `delete_file_rows(path) -> usize`.
  - `park_references(&[UnresolvedReference]) -> usize`, by `row_id`.
  - `set_metadata(key, value, updated_at)`.
- Lookups:
  - `node_by_id`, `nodes_by_ids`;
  - `nodes_by_name`, `nodes_by_qualified_name`, `nodes_by_lower_name` (ASCII case, ruling S-4);
  - `nodes_by_name_prefix(prefix, limit)` (a range, not `LIKE`);
  - `nodes_by_file`;
  - `edges_out` / `edges_in (id, kinds)` in the fork's order; `edges_out_of` / `edges_into (ids, kinds)`, batched
    for traversal;
  - `pending_references_after(after_row_id, limit, prerequisites)`;
  - `file_by_path`, `all_files`, `file_hashes`;
  - `metadata(key)`.
- Counts: `counts() -> GraphCounts { nodes, edges, files, pending_references }`; `node_kind_counts`,
  `edge_kind_counts`, `file_language_counts`.
- Types: `StoreError::{Kit, Row, Wsl, NoIndex, InvalidPath, SchemaVersion, ReadOnly}`, `StoreBatch`, `BatchReport`,
  `GraphCounts`.
- `store::schema`: `store_schema()`, `STORE_KIT_ID` (`tessera.store`), `STORE_SCHEMA_VERSION` (1).
- `store::location`: `database_path(project_root)`, `DATABASE_FILENAME` (`tessera.db`),
  `remove_database_files(db_path)`.
- `store::wsl`: `WslSharedIndexError`.
- `store::reference_tail`: `reference_name_tail(name, kind)`, `module_tail(path)`, `member_tail(name)`.
- `store::row`:
  - `SqlValue`, `ColumnSource`, `RowError`, `ABSENT_COORDINATE`;
  - the `*_to_columns` / `*_from_row` pairs for `Node`, `Edge`, `FileRecord`, `UnresolvedReference`;
  - `storage_values` / `sql_row`, the converters to and from the Kit's `TypedValue`.

## Internal map
- `schema/`: one file per table, `store_indices.rs`, `store_schema.rs`, the kit id and the version.
- `database/`:
  - `store.rs` (the type) and one file per method;
  - private helpers: `kit_storage`, `kit_error`, `in_transaction`, `query_mapped`, `text_eq`, `text_in_chunks`,
    `kinds_in`, `ascending`, `value_counts`, `insert_nodes`, `insert_edges`, `node_values`, `reference_values`,
    `require_writer`;
  - `test_store.rs`, a test-only fixture.
- `location/`, `wsl/`: ported from the fork's `src/db/index.ts`, `src/directory.ts`, `src/db/wsl-shared-index.ts`.
- `reference_tail/`, `row/` (`read/`, `write/`: one column convention per file).

## Invariants
- **Every column is `Int` or `Text`.** A reader that skips the Kit's `open` therefore decodes every row exactly.
  `store_schema_tests` guards this.
- **A reader never writes to the file:**
  - it checks that the file exists, because the Kit would create it;
  - it never calls the Kit's `open`, because that runs an `UPDATE` and waits for the writer's lock;
  - it reads the version with a plain query.

  `tests/store/kit_contract.rs` fails if any of these Kit behaviours changes.
- **One writer.** Each `write_batch` / `delete_file_rows` / `park_references` is one `BEGIN IMMEDIATE` transaction;
  the builder writes one file per batch.
- **What the fork's SQL did that the Kit cannot:**
  - Nodes: insert, then upsert on a duplicate id. The last node of a repeated id in a batch wins. Empty id, name or
    file path is skipped.
  - Edges: a duplicate of `(source, target, kind, line, col)` is skipped and the first kept. An absent line or column
    is stored as -1 (`ABSENT_COORDINATE`) so the unique constraint folds coordinate-less edges.
  - Delete by file: explicit deletes replace `ON DELETE CASCADE`.
  - Store-written columns replace expression and partial indexes: `name_lower`, `member_tail`, `module_parked`.
  - `IN` lists are chunked at 30,000, under SQLite's 32,766-parameter limit.
- **Row conventions:**
  - a flag is written 1 or 0 and read as `== 1`;
  - an absent optional is NULL (an edge's coordinates are the exception);
  - JSON is compact, keeps its key order, and reads as `None` when empty, malformed or of the wrong shape;
  - unknown enum text is `RowError::UnknownValue`.
- **The index file is `tessera.db`,** never the fork's `codegraph.db`, so both tools can index one project side by
  side.

## Dependencies
- **In:** `crate::shared`, `persistence-kit`.
- **Out:** nothing in the crate calls `store` yet. The builder (sync), the tools and the server are its callers.

## Validation
- `make zone-test-one DIR=src/store`
- `make zone-test-one DIR=tests/store`; the measurement: `CARGO_TEST_ARGS="--release -- --ignored --nocapture"`.
- `make check`
- `make zone-test-status`

## Open
- PersistenceKit changes asked of Bob: a read-only open (Q1) and a batch insert (Q2); see the design note.
- Name search, the synthesis metadata columns, `name_segment_vocab` and `synthesis_inputs` come as Kit migrations
  when a lane asks for them.
- `importPathKeys` and `moduleReferenceKeys` (`reference-tail.ts`) are sync's retry keys and are not ported.
