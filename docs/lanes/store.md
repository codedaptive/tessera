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
  - `write_batch(&StoreBatch { nodes, edges, references, files }) -> BatchReport`: one transaction, of one file's
    rows or of several files gathered (see Bulk load).
  - `delete_file_rows(path) -> usize`.
  - `park_references(&[UnresolvedReference]) -> usize`, by `row_id`.
  - `delete_references_by_row_id(&[i64]) -> usize`: the references a resolution pass processed, by `row_id`, one
    transaction, chunks of 30,000; siblings of the same caller and name stay; returns the rows removed.
  - `set_metadata(key, value, updated_at)`.
- Lookups:
  - `node_by_id`, `nodes_by_ids`;
  - `nodes_by_name`, `nodes_by_qualified_name`, `nodes_by_lower_name` (ASCII case, ruling S-4);
  - `nodes_by_name_prefix(prefix, limit)` (a range, not `LIKE`);
  - `nodes_by_file`;
  - `nodes_by_kind(kind)`: every node of a kind, by file, start line, id (byte-wise), no limit;
  - `cobol_files_by_stem(member)`: COBOL `file` nodes named `<member>.<ext>`, ASCII case ignored, by file path (a
    range on `name_lower`);
  - `edges_out` / `edges_in (id, kinds)` in the fork's order; `edges_out_of` / `edges_into (ids, kinds)`, batched
    for traversal;
  - `pending_references_after(after_row_id, limit, prerequisites)`;
  - `references_from(node_id, kinds)` and `references_from_nodes(ids, kinds)`: references of any status from one node
    or many, ordered by (node id,) reference name, row id; no kinds read nothing;
  - `file_by_path`, `all_files`, `file_hashes`;
  - `metadata(key)`;
  - `node_catalog_after(after_row_id, limit)`: at most `limit` nodes with a row id above `after_row_id`, in row id
    order (the order nodes were first stored), each as a `CatalogNode` (row id, id, name, qualified name, kind,
    language, file path; no other column read). A keyset seek on SQLite's `rowid`: start at 0, pass each page's last
    `row_id`, an empty page is the end. Pages are separate reads; a caller wanting one consistent catalog checks
    `revision` before and after;
  - `node_catalog_of_file(path)`: the same for one file's nodes, in row id order;
  - `revision()`: the change stamp (see Invariants), 0 before any commit.
- Counts: `counts() -> GraphCounts { nodes, edges, files, pending_references }`; `node_kind_counts`,
  `edge_kind_counts`, `file_language_counts`.
- Types: `StoreError::{Kit, Row, Wsl, NoIndex, InvalidPath, SchemaVersion, ReadOnly}`, `StoreBatch`, `BatchReport`,
  `GraphCounts`, `CatalogNode`.
- `store::schema`: `store_schema()`, `STORE_KIT_ID` (`tessera.store`), `STORE_SCHEMA_VERSION` (1).
- `store::location`: `database_path(project_root)`, `DATABASE_FILENAME` (`tessera.db`),
  `remove_database_files(db_path)`.
- `store::wsl`: `WslSharedIndexError`.
- `store::reference_tail`: `reference_name_tail(name, kind)`, `module_tail(path)`, `member_tail(name)`.
- `store::row`:
  - `SqlValue`, `ColumnSource`, `RowError`, `ABSENT_COORDINATE`;
  - the `*_to_columns` / `*_from_row` pairs for `Node`, `Edge`, `FileRecord`, `UnresolvedReference`;
  - `catalog_node_from_row`, the catalog's projected `nodes` row (with `rowid`) as a `CatalogNode`;
  - `storage_values` / `sql_row`, the converters to and from the Kit's `TypedValue`.

## Internal map
- `schema/`: one file per table, `store_indices.rs`, `store_schema.rs`, the kit id and the version.
- `database/`: one folder per part, one file per `Store` method or helper, each folder's `mod.rs` at most 150
  lines (charter rule 3). Each folder's `mod.rs` `pub use`s its public types and `database/mod.rs` re-exports them,
  so paths outside stay `crate::store::...`. Helpers are visible to the whole of `database`
  (`pub(in crate::store::database)`), no further; other folders reach them by module path.
  - `base/`: `store.rs` (the type), `connection.rs` (the Kit storage and its row interface, held behind a lock so
    the writer can replace them), `store_error.rs`, `open_writer`, `open_reader`, `close`, `path`,
    `schema_version`; helpers `kit_storage`, `kit_error`, `is_wal_database`, `lock_connection`, `rows`,
    `require_writer`, `in_transaction`, `write_transaction`, `reconnect`;
  - `writes/`: `write_batch` (`store_batch.rs`, `batch_report.rs`), `delete_file_rows`, `park_references`,
    `delete_references_by_row_id`, `set_metadata`; helpers `insert_nodes`, `insert_edges`, `node_values`,
    `reference_values`;
  - `reads/`: the lookups of the public surface, from `node_by_id` to `metadata`;
  - `counts/`: `counts` (`graph_counts.rs`), `node_kind_counts`, `edge_kind_counts`, `file_language_counts`; helper
    `value_counts`;
  - `search/`: `node_catalog_after`, `node_catalog_of_file` (`catalog_node.rs`), `revision`; helpers
    `catalog_rows`, `read_revision`, `bump_revision` (called by `base/write_transaction`), `revision_key`;
  - `query/`: helpers shared by reads and writes: `query_mapped`, `text_eq`, `text_in_chunks`, `kinds_in`,
    `reference_kinds_in`, `ascending`;
  - `test_store.rs` and `test_references.rs`, test-only fixtures, at the top of `database/`.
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
- **One writer.** Each `write_batch` / `delete_file_rows` / `park_references` / `delete_references_by_row_id` is one
  `BEGIN IMMEDIATE` transaction (`Store::write_transaction`).
- **The revision moves with every committed write transaction, and only then.** `write_transaction` runs
  `bump_revision` after the work succeeds, inside the same transaction: one read and one upsert of the
  `project_metadata` row `revision` (decimal text). So each `write_batch`, `delete_file_rows`, `park_references` and
  `delete_references_by_row_id` that commits moves it by one, even one that changed no row (an empty batch, a path
  with nothing stored): a needless move costs a sidecar a check, a missed one a stale search. A rolled-back
  transaction or a failed `COMMIT` takes the new value with it. `set_metadata` is not a write transaction and does not
  move it. The first commit on a store starts it from the clock in microseconds, not 1, so an index discarded and
  rebuilt starts above every value the old one reached. An unreadable value is an error, never a restart.
  `revision_tests.rs`, `write_transaction_tests.rs` and `tests/store/search_reads.rs` pin this.
- **Catalog order is `rowid` order.** A node upserted under a stored id keeps its row id; a file deleted and written
  again gets new, higher ones. The fork's `INSERT OR REPLACE` instead moves a node stored again without a delete to
  the end. A sync deletes a file's rows before writing its new ones (sync's `prepare_replacement`), so on that path
  the orders agree; a stored id written again without a delete is where they differ.
  `tests/store/kit_contract.rs` pins that the Kit's quoted `"rowid"` reads SQLite's row key.
- **A failed `COMMIT` never leaves a transaction open** (Kit issue 4, `docs/MOOT-KIT-ISSUES.md`). The Kit lowers its
  depth before `COMMIT`, so after a failed commit its rollback does nothing and its next `BEGIN` fails. The store
  replaces the writer's connection instead (`Store::reconnect`): closing the old one rolls its transaction back and
  frees the write lock; the Kit's `open` then runs on the new one. The commit's error is still returned.
  `write_transaction_tests.rs` and `tests/store/failed_commit.rs` force the failure with a foreign key deferred to
  `COMMIT`, added from a raw connection, and show the next write commits.
- **What the fork's SQL did that the Kit cannot:**
  - Nodes: insert, then upsert on a duplicate id. The last node of a repeated id in a batch wins. Empty id, name or
    file path is skipped.
  - Edges: a duplicate of `(source, target, kind, line, col)` is skipped and the first kept. An absent line or column
    is stored as -1 (`ABSENT_COORDINATE`) so the unique constraint folds coordinate-less edges.
  - Delete by file: explicit deletes replace `ON DELETE CASCADE`.
  - Store-written columns replace expression and partial indexes: `name_lower`, `member_tail`, `module_parked`.
  - `IN` lists are chunked at 30,000, under SQLite's 32,766-parameter limit.
- **Row conventions:**
  - a flag is written 1 or 0 and read as `== 1`, so a node flag or a file's `generated` written as `None` reads back
    `Some(false)`: the store always holds a known value, as `FileRecord::generated`'s doc says
    (`tests/store/unknown_flags.rs`);
  - an absent optional is NULL (an edge's coordinates are the exception);
  - JSON is compact, keeps its key order, and reads as `None` when empty, malformed or of the wrong shape;
  - unknown enum text is `RowError::UnknownValue`.
- **The index file is `tessera.db`,** never the fork's `codegraph.db`, so both tools can index one project side by
  side.

## Bulk load
- **No new API.** `StoreBatch` takes any number of files' rows, and the builder's `write_bundles` already gathers
  several bundles into one batch; how many is sync's `IndexOptions::files_per_batch` (0, so 1, by default).
- **Advised bound, not enforced: at most 200 files (about 40,000 rows) per batch,** for sync's `files_per_batch`;
  `write_batch` checks no size. At 200 files a full build does half the work of
  one file per batch (table below), and a batch holds SQLite's write lock for about 2 s. Readers are not blocked
  (WAL); the bound limits the builder's memory (the gathered rows; `write_bundles` copies them) and how long a
  failed batch loses. 200 was the largest size measured.
- **A sync stays one file per batch:** a typical edit changes 1 to 5 files, and one file's delete and write cost
  about 60 ms of CPU (table below), almost all of it the delete's `COMMIT`.

## Measurements (`tests/store/measurement.rs`)
200,000 nodes, 600,000 edges, 4,000 files, release build, 2026-10-31. The machine was shared (load average about
50), so wall time swung by up to 2x between runs; changes were judged by instructions retired, which load barely
moves, with CPU time as a check.

| Write of the whole graph | instructions | CPU | wall |
|---|---|---|---|
| 1 file per batch (the builder's default) | 479 G | 79.0 s | 113 s |
| 10 files per batch | 447 G | 76.1 s | 99 s |
| 50 files per batch | 323 G | 51.9 s | 61 s |
| 200 files per batch | 241 G | 37.9 s | 40 s |

| Per file, on the full store | instructions | CPU | wall |
|---|---|---|---|
| `delete_file_rows` | 236 to 241 M | 43 to 45 ms | 61 to 76 ms |
| one-file sync: delete + write | 328 to 332 M | 59 to 63 ms | 84 to 114 ms |
| of which the write | 49 to 50 M | 7.5 to 9.2 ms | 8 to 15 ms |

Before this work, with the same code paths, the same write at 1 file per batch took 165.9 s wall and
`delete_file_rows` 86.7 ms (repeats of random files included).

Where a delete goes (a probe on the 200-files-per-batch store, CPU per file): `COMMIT` 36 ms, deleting the edges into
the file's nodes 11 ms, the edges out of them 2.2 ms, the nodes 2.2 ms, everything else under 0.3 ms. A sample of the
write shows `pwrite` and `pread` far ahead of everything else: with the Kit's 2 MB page cache (Kit issue 1) SQLite
spills dirty pages to the WAL and reads them back. The edges into a file sit at scattered pages of the table and of
four of its five indexes, so the delete dirties many pages whatever order its statements take.

The revision bump (`measure_the_revision_bump`, a 200-files-per-batch store, 1,000 empty batches against 1,000
empty raw Kit transactions): **0.19 M instructions and 0.028 ms CPU per write transaction**, the bump's read and
upsert plus the pages it adds to the `COMMIT`. That is 0.4 % of a one-file write (49.7 M) and 0.06 % of a one-file
sync (329 M). The same run's 200-files-per-batch write measured 243.9 G against 241 G in the table, 1.2 % more;
the bump accounts for 4 M of the 2.9 G (20 batches), so the rest is a difference between runs, not the bump. Reading the whole catalog through a reader, 200,000 rows in pages of 10,000: 0.27 s wall, 3.38 G instructions.

Tried and not kept, because the numbers did not move:
- Nodes sorted by id and edges by their unique key before insert: 239.8 G instructions against 240.3 G at 200 files
  per batch; CPU within the run-to-run noise.
- One `source IN … OR target IN …` delete for a file's edges instead of two: 238.5 M instructions per delete
  against 239.3 M.

## Dependencies
- **In:** `crate::shared`, `persistence-kit`.
- **Out:** nothing in the crate calls `store` yet. The builder (sync), the tools and the server are its callers.

## Validation
- `make zone-test-one DIR=src/store`
- `make zone-test-one DIR=tests/store`; the measurement:
  `CARGO_TEST_ARGS="--release -- --ignored --nocapture --test-threads=1"` (about 7 minutes; one test at a time so the
  timings do not overlap); the bump and catalog alone: add `measure_the_revision_bump` (about 1 minute).
- `make check`
- `make zone-test-status`

## Open
- PersistenceKit: no Kit changes (ruling R-6). The store works around issues 1 to 4 in `docs/MOOT-KIT-ISSUES.md`;
  a settable page cache (issue 1) is what would cut the delete's `COMMIT`, and is rechecked at each Moot release.
- Name search, the synthesis metadata columns, `name_segment_vocab` and `synthesis_inputs` come as Kit migrations
  when a lane asks for them.
- `importPathKeys` and `moduleReferenceKeys` (`reference-tail.ts`) are sync's retry keys and are not ported.
