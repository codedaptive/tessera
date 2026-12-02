# 0045. Done gains a third part: the promises an outside review checked

- Date of the decision: 2026-12-02
- Decided by: Bob (relayed by creator, #18898, marked required); the spec wording is Designer-Tessera's.

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, Done: three parts instead of two halves. The new third part, "the promises kept", adds items 12 to 16:
  - 12, two scorecards kept apart (parity, and correct answers against an independently labelled set);
  - 13, no answer passes an absence off as a fact;
  - 14, uncertainty travels with the answer;
  - 15, a freshness contract;
  - 16, a portable build.
- `MISSION-tessera-2026-10-30.md`, "What it's built from", item 2: the mootx01-ee pin for the Moot Kits is a stage on the way; Done needs the published repos.
- `SPEC-codegraph-server-2026-10-30.md`: three new sections, rules 45 to 56. Absence: the completeness line and its closed list of reasons, empty answers, and what `affected` measures. Uncertainty: which edges are marked, and what the confidence number means. Freshness: the index state, one state per answer, source and relationships from the same state, and builds cut short.

## Why

A blind outside review of Tessera found five places where the answers promise more than they keep:

- an empty `callers` answer reads as "nothing calls this";
- edges bound by a name alone look the same as edges bound by a type;
- the confidence number looks like a probability;
- an answer can mix source read from disk with relationships from an older index;
- a clone cannot build without access to a private repo.

It also found that matching the fork says nothing about being right where both tools are wrong.

Bob's rule for all five: bring the code up to the promise, and never weaken the promise to fit the code. He made them Done conditions of the first milestone.

The spec settles what the request left open:

- Name-only and low-confidence use the tests `suspects` already uses (its candidate edge and the fork's 0.8 line), so the new marks and `suspects` cannot disagree.
- The new lines and fields change no entry, so parity (Done, item 1, which compares entries and not text or JSON fields) is unaffected.
- The write count starts at 0 and counts finished jobs (Coord-store #18916). An index made before rule 56 is not read as complete, since nothing shows whether its last job finished. It gets one sync on first open, and says `incomplete-index` until that sync finishes. Reading it as complete would have weakened the promise to fit the indexes that already exist.
- The correct-answers scorecard has no pass mark, since Bob asked for both numbers published and set none. It is met when the numbers are published and every wrong answer is either fixed or an open order.
- The portable build answers Orc-Tessera's question (#18897): the three Kits come from `codedaptive/mootx01-ee`, which is private. The mission already named the published Moot repos as the source (ADR 0003) and the pin as the stopgap until Moot publishes (ADR 0020). Done now needs the published repos. Vendoring a private repo's code into a public one was not chosen: that would publish code its owner has not published.

## Consequences

- Orc-Tessera cuts orders for items 12 to 16 in the lanes that own the code: resolve for the confidence table, tools and server for the marks and lines, store and sync for the index state and builds cut short, and parity for both scorecards.
- The labels for item 12 are written by an agent outside the resolver's lane, which has never seen either tool's answers on the set, and they are committed before either tool runs on it.
- Item 16 needs Moot to publish the Kit APIs Tessera uses: `checkpoint_wal`, `with_bulk_writes`, `with_indices_dropped` and the others `Cargo.toml` lists against the pin. None of the published Moot repos carries them (checked 2026-12-02: `moot-system` at v1.1.0, `moot-memory`, `moot-core`, `moot-cognition` and `moot-semantics`). That request goes to Moot through creator. Until it is met, item 16 is open, and nothing else waits on it.
