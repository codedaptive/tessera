# 0064. `inline-check` lists its call sites whether or not the function can be inlined

- Date of the decision: 2026-12-07
- Decided by: the designer, from the Xiu contract (`SPEC-ting-xiu.md`, C3) and server spec rules 45, 57, 59 and 64,
  while Bob was away. Asked by Orc-Tessera (#20812) from tools' build of rule 64 (#20806); both picked the same.

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 64: a new `call_sites` bullet. Both `inlinable: true` and
  `inlinable: false` list the call sites (B1's `use` places from `calls` edges, each with `side_effects`), beside
  `files` and a completeness. Before, only `inlinable: false` gave them. In a true answer every call site has
  `side_effects: false`.
- Rule 64, reason 5: a call site whose arguments cannot be read counts as passing one with side effects. That is a
  place where the name cannot be found on its line, or one with no argument list after the name.
- Rule 45 names `inline-check` answers that list call sites among the answers that say whether they are complete.
  Rule 57 leaves a stale file's call sites out, as it does `references`' places, and counts a call site among what
  a completeness may be missing.

## Why

- Xiu inlines by replacing every call (its acceptance item A21). The true answer is when it needs the call sites.
  B1's `use` places do not say which uses are calls: a function passed as a value is a `use` too, and replacing it
  with the body would break the code. One answer also reads one index state (rule 54), so the body and the call
  sites agree.
- The contract's C3 keys stay as written. Like `files`, completeness and the state lines that rule 57 adds to every
  answer, `call_sites` is one more key on the true answer.
- An inline with `--delete` that misses a call site breaks the build, so the call sites carry rule 45's
  completeness, as B1's places do.
- Reason 5 says when an argument has no side effects and puts everything else on the other side. An argument list
  Tessera cannot read is not shown to be free of them, so it falls there. The error goes toward not inlining, which
  changes no code; the wrong way round would reorder or repeat an effect.

## Addendum (extract #20848, same day)

An argument list that holds a parse error also cannot be read, so the call site counts as passing an argument with
side effects. It is the same reasoning as for a missing list.

## Consequences

- Tools builds `call_sites` and its completeness into both answers. An `inlinable: true` answer can still be
  incomplete, and Xiu decides what to do with that.
- A call site with `verified: false` and no readable argument list makes the answer `inlinable: false` with
  `side-effect-arg`, even when the guess belongs to another function of the same name. That holds only when reasons
  1 to 4 don't apply first.
- For Bob's review: the true answer's added key, and reading an unreadable argument list as having side effects.
