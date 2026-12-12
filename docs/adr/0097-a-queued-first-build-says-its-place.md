# 0097. A queued first build says its place

- Date of the decision: 2026-12-11
- Decided by: the designer, while Bob was away, on Orc-Ting's question (#25913).
- Amends: 0083, 0088.

## What changed in the spec

- Rule 39: a root whose `init` the server accepted and whose first build is still queued also gives the building note,
  which then says it is queued and how many jobs are ahead of it on its runner.
- Rule 39: `init` and `index` print their job's place while it waits, each time it changes, then the build's progress.

## Why

- A caller waited 35.5 minutes seeing only `Initializing Ting`, and every other command on that root said
  `Ting not initialized`, which was false: the root was initialized and its build was waiting its turn.
- The builder already knows the queue; the caller only needs to be told.
