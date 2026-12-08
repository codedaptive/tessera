# 0067. Every answer from an incomplete index gives `incomplete-index`, in rule 45's forms

- Date of the decision: 2026-12-08
- Decided by: the designer, from server spec rules 45, 46, 53 and 56 and the form `ccting status` already gives, while
  Bob was away. Asked by Orc-Tessera (#21345), from tools' Done 15 hand-back (#21336;
  `workcrews/tools/ledger/reports/tools-done15-freshness-handback.md`:18). Orc's pick, a new line
  `Index incomplete: ...` with a JSON `"incomplete": true`, was not taken.

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 56: "An answer from an incomplete index ... gives `incomplete-index`"
  now says how every answer gives it.
  - An answer rule 45 names gives it among its reasons, as before.
  - Any other answer (`symbol`, `symbols-in`, `changed`, `status`, `explore`, `node`, `search` and the rest) gives it in
    rule 45's completeness line and object, holding that reason alone. From a complete index it gives neither, and it
    never prints `Complete.`.
  - `status` never says an incomplete index is up to date.
- Rule 53's guidance object carries `completeness` for the answers rule 45 names, or from an incomplete index.
- Rule 57's **Completeness** bullet: every other Part A, B or C answer carries a completeness only from an incomplete
  index.
- Rule 63, wording only: a path the index held when the call began is caught up first; `stale: false` once the
  catch-up removes its record. This is Kong's wording from his review of the absent-file lines (`e562f844`, #21254); the old
  text said "still holds", then "holds no record", which read as a contradiction.

## Why

- Rule 56 already said "an answer" and "its answers", with no exception, so `incomplete-index` was owed on every
  answer. It did not say where an answer with no completeness puts it. Rule 45's line and object are the only form the
  spec has for a rule 46 reason.
- `ccting status` already gives it that way (`crates/cli-index/src/status_command/render_status_text.rs`:16-38,
  `render_status_json.rs`:62-63). It prints the completeness line and object only when a layer is not complete, and
  it drops "Index is up to date" then. This decision makes the spec say what landed and asks the other answers to
  match it. Rule 45 already requires the CLI and MCP forms of one answer to give the same line and object.
- A second form, a new line and a new JSON field, would mean the same fact had two shapes depending on the answer.
  Xiu already reads `completeness` on its Part B and C answers.

## Consequences

- Tools: the shared one-state endings (`crates/tool-support/src/handlers/one_state_text.rs`, `one_state_json.rs`)
  add the line and object for an answer with no completeness when its state is incomplete. `codegraph_status`
  matches `ccting status`.
- Rules 45 and 46 are unchanged: an answer rule 45 does not name still does not say whether it is complete from a
  complete index.
- For Bob's review: the text line reads `May be missing edges: ...` on answers that list no edges.
