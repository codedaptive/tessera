# Moot Kit issues Tessera works around (R-6)

Each entry: the Kit, what is wrong, the workaround in Tessera, and the release it was last checked against.
At each new Moot release, recheck every open entry; a fixed one moves to Closed and its workaround is removed.

## Open

1. **PersistenceKit: page cache not settable.** `sqlite.rs:1004-1009` sets no `cache_size` or `temp_store`, so SQLite keeps its 2 MB default (the fork uses 64 MB). Store writes 200k nodes + 600k edges in 175 s, and deleting one file's rows takes 60 to 76 ms (36 ms of it the `COMMIT`: dirty pages spill to the WAL and are read back). Workaround (measured, `docs/lanes/store.md`, "Measurements"): the builder gathers up to 200 files per batch on a cold build (the write: 166 s to 40 s); a sync stays one file per batch. Sorting inserts by key and merging the edge deletes did not help and were not kept. Checked: v1.1.0.
2. **PersistenceKit: no batch insert.** Only per-row inserts through `RowStore`. Workaround: `write_batch` takes any number of files' rows in one transaction (as 1). Checked: v1.1.0.
3. **PersistenceKit: no read-only open.** Every `open` runs an `UPDATE` and DDL, so a reader blocks behind a writer. Workaround: readers skip `open`, guarded by `tests/store/kit_contract.rs`. Checked: v1.1.0.
4. **PersistenceKit bug: a failed `COMMIT` leaves the transaction open.** `nest_commit` (`sqlite.rs:716-728`) lowers `tx_depth` before `COMMIT` runs, so a failed `COMMIT` leaves depth 0 with the transaction still open. The Kit's own rollback is a no-op after it. Workaround: after a failed commit the store replaces the writer connection (`tests/store/failed_commit.rs`). Checked: v1.1.0.

Source: design/Orc-Tessera/ledger/reports/persistencekit-questions-for-bob.md (Orc-Tessera, 2026-10-31).

5. **CorpusKit (search, tools lane): no incremental refresh for readers.** `InvertedIndexStore` caches the whole built index per instance, cleared only by its own writes (`inverted_index_store.rs:40-42,391-411`); any change means a full reload (7 s at 200k nodes). Workaround: a base file plus a delta file, a generation check, a background reopen of the base. Checked: v1.1.0.
6. **CorpusKit: slow per-document indexing.** `index()` runs an uncached `conn.execute` per term: 115 s for 200k nodes. Workaround: full builds through `IngestPostingsShard` (9 s); per-file changes only in the delta. Checked: v1.1.0.
7. **CorpusKit: a shard-built file lacks the item index** (`inverted_index_store.rs:490-500` against `:134`), so `remove` on it scans. Workaround: the base is never edited. Checked: v1.1.0.
8. **CorpusKit: no prefix query and no vocabulary read.** Workaround: Tessera's own `search_terms` table. Checked: v1.1.0.
9. **CorpusKit: no positions, so no phrase query.** Workaround: an adjacency check on the re-tokenized node columns. Checked: v1.1.0.
10. **CorpusKit: no per-field weights; idf+1 fixed and scores quantized; term frequency and length not returned.** (`BM25Parameters` are caller-set: Tessera uses b = 0; found by the tools lane in `search-sidecar`.) Workaround: Tessera ports FTS5's BM25 and uses the Kit for match sets only. Checked: v1.1.0.
11. **CorpusKit: zero-impact postings are unreachable** (they quantize to 0 and the WAND pivot needs more than 0), so a term in nearly every document matches nothing. Workaround (as built in `search-sidecar`): padding documents, `docs / 100 + 1` per tier with BM25 b = 0, instead of a scan. Checked: v1.1.0.
12. **CorpusKit: memory.** Postings keep a `String` item id each: about 1 GB at 200k nodes. Workaround: none cheap. Checked: v1.1.0.
13. **CorpusKit: no document-length sum or corpus statistics read.** Workaround: Tessera's `search_meta` counters. Checked: v1.1.0.

14. **PersistenceKit: no open-without-create.** `SqliteStorage::new` creates a missing file, so a reader that races a sidecar discard can leave an empty file behind. Workaround: an identity check of the file before and after the open (`workcrews/tools/ledger/reports/search-sidecar.md`). Checked: v1.1.0.

15. **QueueKit (sync lane): four behaviours the builder queue works around** (`src/sync/queue/`). (a) A claim takes every ready job of a stream, not one. (b) The Kit never deletes done rows (the queue prunes them: `prune_done`). (c) A failed commit leaves the transaction open (the same cause as 4; the queue reconnects). (d) The drain lease is a fixed 15 s of wall clock, so a restarted builder waits for the old lease to lapse; the client therefore waits up to 28 s for a restarted builder (the fork waits 8 s). Workarounds as the sync lane built them. Reported against v1.1.0 by the sync lane; not rechecked against the Kit source by me.

16. **PersistenceKit: no change-stamp or transaction-state read.** No way to read `total_changes()` or `PRAGMA data_version` on the store's connection, nor whether a transaction is open, so the fork's `getDominantFile` memo (`queries.ts:1320-1360`, keyed on both) cannot be ported as written (store lane, store-explore-reads). Workaround (S-16): the memo is keyed on `Store::revision()`, kept only on a reader store, and lives on the `Store`. Checked: v1.1.0.

17. **PersistenceKit: no read-only inspection and no SQLite error codes.** Connection setup always switches the file to WAL (`sqlite.rs:968-1009`), there is no read-only option (`storage.rs:472-475`), and errors flatten SQLITE_NOTADB into backend text (`error.rs:46-48`), so the fork's `isInitialized` schema probe (read-only open, `sqlite_master` lookup, NOTADB means "not a database") cannot run through the Kit (store lane, store-is-initialized, `workcrews/store/ledger/reports/store-is-initialized-capability.md`). Workaround (S-19, amended for store-reader-no-own-fd): the Kit's own binding, `rusqlite` 0.31 with no features, opened read-only for two checks only, each in its own file under `src/store/location`: the schema probe (`probe_schema`) and the reader's WAL check (`probe_wal`, which replaces a header read through our own descriptor); no other SQL goes through it. Checked: v1.1.0.

Source for 5 to 13: workcrews/tools/ledger/reports/search-core-design.md section 5 (tools lane, 2026-10-31); 14 and the updates to 10 and 11: search-sidecar.md (tools lane, 2026-10-31); 15: `workcrews/sync/ledger/memory/builder-queue.md` and builder-process PUSHED (sync lane, 2026-10-31 21:52).

## Closed
