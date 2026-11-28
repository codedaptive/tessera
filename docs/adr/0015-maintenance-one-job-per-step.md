# 0015. Maintenance is one job per step; the Kit release check reads the published repos' tags

- Date of the decision: 2026-11-04
- Decided by: the designer, answering a question from the sync lane. The ruling said the spec text would change when Bob agreed; it was written into the spec on 2026-11-28, with Bob's go to fold the rulings in
- Formerly RULINGS.md R-19

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, "Maintenance", rule 16: maintenance is one job per step, the TRUNCATE step one job per index; a client call never queues behind maintenance and at most waits for the one step already running; index work a step finds is an ordinary sync job.
- `SPEC-codegraph-server-2026-10-30.md`, "Maintenance", rule 17, last step: where the Kit release check reads releases from, and that it only records.

## Why

The builder runs one job at a time by design. Per-step jobs give the bound without a second writer beside the builder, and a TRUNCATE on one index is short. A release is published when its tag is on the published repo, and listing the remote's tags sees it without changing the checkout.

## Consequences

- "Never waits on maintenance" became "never queues behind maintenance".
- Not chosen: a separate maintenance thread; one job for the whole window; the local checkout's tags; the version recorded in a document; fetching or pulling.
