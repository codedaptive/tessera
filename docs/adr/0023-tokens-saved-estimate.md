# 0023. Every answer that replaces reading opens with a tokens-saved estimate

- Date of the decision: 2026-11-20
- Decided by: Bob
- Formerly RULINGS.md R-33

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, "Tokens saved", rules 24 to 31, added: the line and its ask, the baseline, the JSON `saved` object, the off switch, the `savings.jsonl` record, the help text, parity and its place after Done.
- `SPEC-codegraph-server-2026-10-30.md`, rule 14: the session key is its one exception.
- `MISSION-tessera-2026-10-30.md`, "Beyond the fork", Tokens saved.
- Bob changed three points before the text went into the spec on 2026-11-28. Each record line carries the session key and none is written without one. The baseline is the files the agent would have read (at most 8 per call, each credited once per session), not every file the answer covers. The help text calls the number an estimate of the reading replaced, not an upper bound.

## Why

The saving is the reason to use the tool. The line puts it where the user sees it.

## Consequences

- Tessera's output differs from the fork's by this line, so parity runs with the switch off.
- It is a milestone after Done.
