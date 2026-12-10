# 0072. The Moot Kits come from the public Moot SDK at v1.1.8

- Date of the decision: 2026-12-09
- Decided by: Bob, 2026-12-09 (creator #23538, his go for Moot's SDK publish sdk-v1.1.8): "When moot's Backporter
  posts the tags, Ting repins its three Kits from mootx01-ee rev 1570c8ca to those public repos at v1.1.8 (an orc
  change through G7), so the release builds on GitHub." Asked of the designer by Orc-Tessera (#23540); written in by
  the designer.
- Amends: 0059 (the Kits no longer stay at the mootx01-ee pin until Done), 0020 (the return to the published repos
  it foresaw is made here) and 0045 (the Kit source item 16 needs is now published).

## What changed in the mission

- `MISSION-tessera-2026-10-30.md`, "What it's built from", item 2: PersistenceKit and QueueKit come from `moot-system`,
  CorpusKit from `moot-memory`, at one release tag that `Cargo.toml` names: v1.1.8. The mootx01-ee pin and its
  "until Done" wording are gone.
- Done item 16, last bullet: the Kit calls Tessera uses are published in the public Moot SDK v1.1.8. Item 16 still
  does not hold Done; the third part is met by items 12 to 15 (Bob, 2026-12-07, unchanged).
- `docs/MOOT-KIT-ISSUES.md` names v1.1.8 as the Kits' source. `docs/lanes/store.md` and `docs/lanes/sync.md` no
  longer name the pin.
- The server spec is unchanged: rule 17's maintenance step already takes a newer Kit release from the tags of the
  Kits' published repos.

## Why

- 0059 kept the pin because the only public release then, `moot-system` v1.1.0, lacked Kit calls Tessera makes. Moot
  has now published them: v1.1.8 of `moot-system` and `moot-memory` (from Moot develop 6dac17f03e; both repos public)
  carries `with_bulk_writes`, `with_indices_dropped`, the SQLite cache size and temp store settings, `checkpoint_wal`,
  `admit` and QueueKit's `purge_completed` (checked in the v1.1.8 tree, 2026-12-09).
- A public release cannot build from a private repo. With the Kits on public tags, Tessera's GitHub release builds
  with no private read token.
- Bob wants the final Done drive to judge Tessera on the Kits it ships with, so the move lands before that drive,
  beside the server change it runs with, and the drive covers both at one commit.

## Consequences

- Orc-Tessera's repin moves `Cargo.toml` and `Cargo.lock` to the two public repos at v1.1.8, and drops the release
  workflow's read token for mootx01-ee and its `dispatch` environment. These lines land in the same batch.
- The Kits pull Moot's own libraries by tag; those need their v1.1.8 tags too, or the lock keeps the older ones (Orc
  #23541).
- Open entries in `docs/MOOT-KIT-ISSUES.md` were last checked at the pin. Its own rule rechecks them at a new release;
  that is the owning lanes' work, and nothing in Done waits on it.
- Item 16's fresh-clone run can now be made at the commit Done is judged on. It still does not hold Done.
