# Moot Kit issues Tessera works around (R-6)

Each entry: the Kit, what is wrong, the workaround in Tessera, and the release it was last checked against.
At each new Moot release, recheck every open entry; a fixed one moves to Closed and its workaround is removed.

## Open

1. **PersistenceKit: page cache not settable.** `sqlite.rs:1004-1009` sets no `cache_size` or `temp_store`, so SQLite keeps its 2 MB default (the fork uses 64 MB). Store writes 200k nodes + 600k edges in 175 s. Workaround: store batches rows into larger transactions, sorted by key. Checked: v1.1.0.
2. **PersistenceKit: no batch insert.** Only per-row inserts through `RowStore`. Workaround: as 1. Checked: v1.1.0.
3. **PersistenceKit: no read-only open.** Every `open` runs an `UPDATE` and DDL, so a reader blocks behind a writer. Workaround: readers skip `open`, guarded by `tests/store/kit_contract.rs`. Checked: v1.1.0.
4. **PersistenceKit bug: a failed `COMMIT` leaves the transaction open.** `nest_commit` (`sqlite.rs:716-728`) lowers `tx_depth` before `COMMIT` runs, so a failed `COMMIT` leaves depth 0 with the transaction still open. Workaround: store rolls back explicitly after a failed commit. Checked: v1.1.0.

Source: design/Orc-Tessera/ledger/reports/persistencekit-questions-for-bob.md (Orc-Tessera, 2026-10-31).

## Closed
