# 0059. The Kits stay at the mootx01-ee pin until Done; item 16 follows Moot's release

- Date of the decision: 2026-12-07
- Decided by: Bob, 2026-12-07 (creator #20192, answering Q-done16-kit-source): "keep building on the Moot Kits at the
  mootx01-ee pin, as you do now. No vendoring, no drop to v1.1.0. The moment Tessera is Done, Bob gets the Moot side of
  those Kit fixes published; item 16's public build follows that release and does not hold Done." Written in by the
  designer.
- Amends: 0020 (the pin is no longer "a stage on the way, not Done") and 0045 (Done no longer needs the published
  repos).

## What changed in the mission

- `MISSION-tessera-2026-10-30.md`, "What it's built from", item 2: Tessera builds on the mootx01-ee pin until it is
  Done. No vendored copy of the Kits and no older published release stands in for it. Once Tessera is Done, Bob has the
  Moot side of the Kit calls published, and the Kits then return to the published repos. That move is item 16's, and it
  does not hold Done.
- Done item 16: a new last bullet says it follows Moot's release and does not hold Done; the third part is met by
  items 12 to 15. Its other bullets are unchanged and are judged when that release is out.

## Why

- The only published Moot release, `moot-system` v1.1.0 (2026-09-18), lacks four Kit calls Tessera makes at eight
  places: `with_bulk_writes`, `with_indices_dropped`, `with_sqlite_cache_size` and `with_sqlite_temp_store` (store
  `with_cold_build.rs:40`, `fold_wal.rs:22`, `with_bulk_index_window_retrying.rs:38` and `:75`, `kit_storage.rs:38-39`;
  search `sidecar_storage.rs:38-39`). Building on v1.1.0 would drop the cold-build bracket and index window that Done
  item 4's speed rests on.
- Vendoring the Kits was the other way to a public build now; Bob chose neither it nor the older release.
- The Moot team is halted (creator #20013), so the release comes after Done, by Bob's hand. Done does not wait on it.

## Consequences

- Nothing in Done waits on a Moot release. `Cargo.toml` keeps the pin at 1570c8ca.
- Item 16's run, a fresh clone on macOS as a user with no private access, is made after Moot's release, at the commit
  that moves the Kits to the published repos.
- For Bob's review: his words put all of item 16 after Done, so its first bullet (no path names one machine) is judged
  then too, though it does not depend on the release.
