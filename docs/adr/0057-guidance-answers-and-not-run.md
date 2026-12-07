# 0057. Guidance answers name their state; a query that did not run is not complete

- Date of the decision: 2026-12-07
- Decided by: the designer, from MISSION Done items 13 and 15 and server spec rules 45, 46 and 53, on the tools
  lane's questions sent by the orchestrator (#20124). Listed for Bob's review on his return.

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 46: a new reason, `not-run`. The answer read the index, but its query
  did not run, so it holds no entries (for example, the text search it needs cannot open).
- Rule 53: a new bullet.
  - An answer that gives guidance in place of entries after it has read the index names its state like any other
    answer. This covers an index that is not caught up and a query that did not run.
  - In JSON it is one object: `message`, then `completeness` (only for the answers rule 45 names), `indexState`, and
    `staleFiles` when a file it used is stale.
  - A refusal given before any index is read names no state, since it read none.

## Why

- Since #19965, the tools lane gives a JSON guidance answer as that object. No spec line named it, so server and
  parity had nothing to build to. The object is what rules 45 and 53 already ask of every answer, with the guidance
  text as its message.
- A guidance answer that ran no query answered `complete: true` with no reasons. Rule 45 made it so: an answer is
  complete when no rule 46 reason applies, and none did. But that answer searched nothing. Calling it complete passes
  an absence off as a fact, which Done item 13 forbids. Giving it no completeness line instead would break item 13's
  "every answer says whether it is complete".
- Rule 46's list is closed, and it says a new reason is a change to the rule. `not-run` is that change: the answer
  says it may be missing edges, and why.

## Consequences

- Tools gives a guidance answer that ran no query `complete: false` with a `not-run` reason. In text, its line is
  `May be missing edges:` with the reason. Tools held this code until the spec was settled.
- Server and parity build to the JSON guidance object as rule 53 gives it.
