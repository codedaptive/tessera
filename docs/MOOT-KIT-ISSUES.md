# Moot Kit issues Tessera works around (R-6)

Each entry: the Kit, what is wrong, the workaround in Tessera, and the release it was last checked against.
At each new Moot release, recheck every open entry; a fixed one moves to Closed and its workaround is removed.

## Open

1. **PersistenceKit: page cache not settable.** `sqlite.rs:1004-1009` sets no `cache_size` or `temp_store`, so SQLite keeps its 2 MB default (the fork uses 64 MB). Store writes 200k nodes + 600k edges in 175 s, and deleting one file's rows takes 60 to 76 ms (36 ms of it the `COMMIT`: dirty pages spill to the WAL and are read back). Workaround (measured, `docs/lanes/store.md`, "Measurements"): the builder gathers up to 200 files per batch on a cold build (the write: 166 s to 40 s); a sync stays one file per batch. Sorting inserts by key and merging the edge deletes did not help and were not kept. Checked: v1.1.0.
2. **PersistenceKit: no batch insert.** Only per-row inserts through `RowStore`. Workaround: `write_batch` takes any number of files' rows in one transaction (as 1). Checked: v1.1.0.
3. **PersistenceKit: no read-only open.** Every `open` runs an `UPDATE` and DDL, so a reader blocks behind a writer. Workaround: readers skip `open`, guarded by `tests/store/kit_contract.rs`. Checked: v1.1.0.
4. **PersistenceKit bug: a failed `COMMIT` leaves the transaction open.** `nest_commit` (`sqlite.rs:716-728`) lowers `tx_depth` before `COMMIT` runs, so a failed `COMMIT` leaves depth 0 with the transaction still open. The Kit's own rollback is a no-op after it. Workaround: after a failed commit the store replaces the writer connection (`tests/store/failed_commit.rs`). Checked: v1.1.0. Backporter (2026-11-04, moot #8600): fixed on develop/1.1.x (2f8422360e) in `sqlite.rs:1137-1179` (`nest_commit` runs COMMIT/RELEASE first, lowers depth only on success, else `nest_rollback`; tests `sqlite.rs:7665`, `:7720`), written 5558618f18 (2026-10-05), on develop 2669dc7b04 (2026-10-13); QueueKit commits through `storage.transaction` (`persistencekit.rs:277`), so the same fix covers item 15(c). Our v1.1.0 (EE 79de0b6db0, 2026-09-18) still has it at `sqlite.rs:724-736`; not published, next SDK release undated. Workaround stays until that release.

Source: design/Orc-Tessera/ledger/reports/persistencekit-questions-for-bob.md (Orc-Tessera, 2026-10-31).

5. **CorpusKit (search, tools lane): no incremental refresh for readers.** `InvertedIndexStore` caches the whole built index per instance, cleared only by its own writes (`inverted_index_store.rs:40-42,391-411`); any change means a full reload (7 s at 200k nodes). Workaround: a base file plus a delta file, a generation check, a background reopen of the base. Checked: v1.1.0. Rechecked against the source 2026-11-04 (tools-kit-recheck); the workaround stays inside the Kit's API (R-13). Backporter (develop/1.1.x 2f8422360e, unpublished): partly; the store reads through the estate `Storage` and has a public `invalidate()` (`inverted_index_store.rs:115`), but no incremental refresh (full `load_state`, `:342`).
6. **CorpusKit: slow per-document indexing.** `index()` runs an uncached `conn.execute` per term: 115 s for 200k nodes. Workaround: full builds through `IngestPostingsShard` (9 s); per-file changes only in the delta. Checked: v1.1.0. Rechecked against the source 2026-11-04 (tools-kit-recheck); the workaround stays inside the Kit's API (R-13). Backporter: fixed on develop, unpublished: `index()` uses `prepare_cached` (`sqlite.rs:4174`), `index_batch` runs one transaction (`inverted_index_store.rs:183`), `index_into` joins the caller's (`:145`). Tessera keeps the bulk shard path until a release has it.
9. **CorpusKit: no positions, so no phrase query.** Workaround: an adjacency check on the re-tokenized node columns. Checked: v1.1.0. Rechecked against the source 2026-11-04 (tools-kit-recheck); the workaround stays inside the Kit's API (R-13). Backporter: not on develop either (`iix_termfreqs` is still term, item, freq).
10. **CorpusKit: no per-field weights; idf+1 fixed and scores quantized; term frequency and length not returned.** (`BM25Parameters` are caller-set: Tessera uses b = 0; found by the tools lane in `search-sidecar`.) Workaround: Tessera ports FTS5's BM25 and uses the Kit for match sets only. Checked: v1.1.0. Rechecked against the source 2026-11-04 (tools-kit-recheck); the workaround stays inside the Kit's API (R-13). Backporter: not on develop either (impacts quantized i32 by contract, `sparse_types.rs:29-33`; `load_state` private).
12. **CorpusKit: memory.** Postings keep a `String` item id each: about 1 GB at 200k nodes. Workaround: none cheap. Checked: v1.1.0. Rechecked against the source 2026-11-04 (tools-kit-recheck); the workaround stays inside the Kit's API (R-13). Backporter: inside the index only on develop (u32 ordinal postings, `inverted_index.rs:232-237`, af0e6fba31); the public `ImpactPosting.item_id` is still a `String`.
13. **CorpusKit: no document-length sum or corpus statistics read.** Workaround: Tessera's `search_meta` counters. Checked: v1.1.0. Rechecked against the source 2026-11-04 (tools-kit-recheck); the workaround stays inside the Kit's API (R-13). Backporter: partly on develop (`document_count` counts the durable `iix_doclens` rows, `inverted_index_store.rs:460`); no total-length or avgdl read (`bm25_weighting.rs:83`).

14. **PersistenceKit: no open-without-create.** `SqliteStorage::new` creates a missing file, so a reader that races a sidecar discard can leave an empty file behind. Workaround: an identity check of the file before and after the open (`workcrews/tools/ledger/reports/search-sidecar.md`). Checked: v1.1.0. Rechecked against the source 2026-11-04 (tools-kit-recheck); the workaround stays inside the Kit's API (R-13). Backporter: not on develop either (`OpenFlags::default()` creates, `sqlite.rs:1502`; `open_existing`, `:2742`, skips DDL only).

15. **QueueKit (sync lane): what the builder queue works around** (`src/sync/queue/`). Rechecked against the Kit source 2026-11-04 (sync-kit-recheck, R-13).
   - (a) A claim takes every ready job of a stream, not one. Recorded gap; the queue's workaround stays.
   - (b) The Kit has no call that deletes done rows, in v1.1.0 or on develop (Backporter, moot #8741). The queue no longer deletes them behind the Kit's API: `prune_done` is removed (S-53, R-14). Done rows accumulate. `BuilderClient::clean_up_queue` is the seam, a no-op until QueueKit publishes its drain call. Bob: the call will come (R-14). The server's maintenance window reaches the seam through `ProjectBuilder::run_maintenance`, which the builder runs as its first step, `MaintainCleanUp` (`crates/builder/src/builder/maintenance/run_maintenance.rs:28`; R-15).
   - (c) A failed commit leaves the transaction open. Same cause as item 4, fixed on PersistenceKit develop but unpublished; the queue still reconnects.
   - (d) Partly a misreading: `DrainLease::with_ttl` is public (`drain_lease.rs:75`). The queue now takes a 3 s lease with a 1 s heartbeat, so the client waits the fork's 8 s (S-52). The heartbeat doesn't check the owner (`drain_lease.rs:117-119`), so a second in-process open is refused, and another process must hold `builder.pid`.

16. **PersistenceKit: no change-stamp or transaction-state read.** No way to read `total_changes()` or `PRAGMA data_version` on the store's connection, nor whether a transaction is open, so the fork's `getDominantFile` memo (`queries.ts:1320-1360`, keyed on both) cannot be ported as written (store lane, store-explore-reads). Workaround (S-16): the memo is keyed on `Store::revision()`, kept only on a reader store, and lives on the `Store`. Checked: v1.1.0.

Source for 5 to 13: workcrews/tools/ledger/reports/search-core-design.md section 5 (tools lane, 2026-10-31); 14 and the updates to 10 and 11: search-sidecar.md (tools lane, 2026-10-31); 15: `workcrews/sync/ledger/memory/builder-queue.md` and builder-process PUSHED (sync lane, 2026-10-31 21:52).

18. **PersistenceKit: no per-connection `journal_size_limit`.** Connection pragmas are fixed (`sqlite.rs:1003-1009`), so a WAL inside one long-lived writer connection keeps its high-water mark after resetting checkpoints (the fork clips it, `src/db/index.ts:47`); the next writer open's heal shrinks it. The heal itself is not a gap (store-wal-heal, R-12): `Storage::perform_maintenance` cancelled through `should_cancel` at the Vacuum boundary (`sqlite.rs:1603-1677`) runs only the TRUNCATE checkpoint, and sizes come from `StorageIntrospection::stats` (`sqlite.rs:1975-2048`). Differences that remain: no PASSIVE checkpoint (TRUNCATE folds and truncates, waiting up to the connection's busy timeout); the maintenance preflight needs free disk at least the live pages (`sqlite.rs:1645-1658`), and a refusal is a no-op the next open retries; the WAL size is frame-derived. S-46 withdrawn by R-12. Checked: v1.1.0.

## Closed

17. **PersistenceKit: no read-only inspection and no SQLite error codes.** Closed 2026-11-04 (store-kit-only; R-12,
R-13, S-49): a misreading. The answers the fork's `isInitialized` probe and the reader's WAL check give come through
the Kit: `SqliteStorage::new` refuses a file that is not SQLite (its `PRAGMA journal_mode=WAL` fails with SQLite's
NOTADB text, `sqlite.rs:1004-1009`), and `current_schema_version_for` reads the store version with no DDL, 0 when the
ledger is absent (`sqlite.rs:1410-1421`). A file the Kit has opened is WAL by construction, so no WAL check is needed.
Connection setup always switching to WAL (`sqlite.rs:1003-1009`; `crates/store/tests/store/kit_contract.rs:151`)
stays a Kit fact: a stray SQLite file at Tessera's own path changes under a probe or reader, a known difference
(S-49), not a workaround. Errors still flatten to text (`StorageError::BackendError { underlying }`, `error.rs:46-48`);
the store matches SQLite's NOTADB message (`StoreError::is_not_a_database`) as it matches the busy message (`is_busy`),
inside the Kit's API. Backporter question (R-13): does develop/1.1.x give NOTADB and BUSY error kinds of their own?
`rusqlite` is now used by tests only.

7. **CorpusKit: a shard-built file lacks the item index.** Misreading (tools-kit-recheck, 2026-11-04): a shard is merged into a store with `merge_shard`, and the store has the item index (`inverted_index_store.rs:134`). Tessera had opened the shard itself as a store; it now merges.

8. **CorpusKit: no prefix query and no vocabulary read.** Misreading (2026-11-04): `InvertedIndexStore::build_index` returns the term map (`inverted_index_store.rs:368-375`). Tessera's `search_terms` table is removed (sidecar format 3); prefix expansion is a range over the tiers' term maps.

11. **CorpusKit: zero-impact postings are unreachable.** Misreading (2026-11-04): only WAND/BMW `top_k` skips zero-impact postings (`inverted_index.rs:359-366`); `InvertedIndex::exhaustive_scan` (`:203-232`) returns them. Padding documents are removed (sidecar format 3).

