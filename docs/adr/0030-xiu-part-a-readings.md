# 0030. What the Xiu contract leaves open for Part A is settled in the server spec

- Date of the decision: 2026-11-28
- Decided by: the designer, from the contract, Tessera's charter and MISSION, while Bob was away

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, new section "Answers for Xiu", rules 32 to 38: the command name, the file hash and `stale`, the symbol id, a file the index does not hold, `symbol` on a stale file, what `parse-check` counts as an error, and what `changed` refuses.

## Why

The tools lane found seven points in `SPEC-ting-xiu.md` Part A that no document settled (`workcrews/tools/ledger/reports/tools-xiu-part-a-cross-zone.md`). Each rule follows the contract's letter where it has one:
- the hash is of "its bytes on disk";
- the id is "<repo-relative path>::<qualified name>";
- "never an old one".

Where the contract is silent, the rule follows Tessera's charter, "What is always true", items 1 and 2: an answer is about the folder as it is now, and when it cannot be complete it says why in plain words.
- The contract says `ccting`, but MISSION names the command `ts`. Renaming it is a separate decision.
- The contract's Python example writes `Class.method`, but the index stores `Class::method`, so the id uses the stored form.

## Consequences

- The contract's Python example (`pkg/mod.py::Class.method`) reads `pkg/mod.py::Class::method` against Tessera. Xiu must not build ids itself.
- `changed` returns a `refused` list beside the contract's `accepted`.
- `symbol` may take longer on a stale file, because it catches the file up first.
- Added the same day (extract, #17712): `parse-check` positions use the index's own base and unit, a 1-based line and a 0-based UTF-16 column, so an error lines up with every other answer.
