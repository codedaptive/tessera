# 0061. What the Xiu contract leaves open for Parts B and C is settled in the server spec

- Date of the decision: 2026-12-07
- Decided by: the designer, from the contract, MISSION (the fork's code decides behaviour) and the code `orphans`
  already keeps, while Bob was away. Asked by Orc-Tessera (#20520) after parity's preflight (#20517) found that
  B1-B3 and C1-C3 have no code and no rule.

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, new section "Answers for Xiu: Parts B and C", rules 57 to 64:
  - 57: the names (Part A's MCP names too), the symbol argument, the `files` list with hashes, completeness and state,
    and `unsupported` for languages other than Rust and Python in Part C.
  - 58: which functions are tests: `orphans`' test rule.
  - 59: `references`: the three place kinds from the index's edges, the span of the name, `verified`, `test-name` and
    what a whole word is.
  - 60: `reachable`: `by` from `orphans`' counted uses, what reaches a symbol with no caller in the index, and when
    `from_outside` is true.
  - 61: `orphaned-by`: one step of `orphans`' rule with the set taken as deleted.
  - 62: `module-path`, as the resolver reads Rust modules and Python packages, including a file not yet created.
  - 63: `imports`, with `from` and `names` as written.
  - 64: `inline-check`: what each refusal reason means for Rust and Python, and what counts as a side effect.
- Rule 45 names `references`, `reachable` and `orphaned-by` among the answers that say whether they are complete.
- The Part A section's opening line points to rules 57 to 64.

## Why

- Done 11 needs all three parts, and the contract gives each answer's shape but not how Tessera decides it.
- Where Tessera already decides the same thing, the rule reuses that code, so two answers never disagree:
  - which functions are tests, what counts as a use, what is a guess, and what reaches a symbol with no indexed
    caller (an entry point, an implementation, a constructor) are `orphans`' rules, ported from the fork;
  - `verified: false` is rule 50's name-only test, which `suspects` and the marks of rule 49 also use;
  - a module path is the one the resolver itself resolves back to the file.
- `reached: false` and an `orphaned-by` list are absences, the kind of answer Done 13 forbids passing off as fact. So
  they carry rule 45's completeness, as `callers` and `orphans` do.
- Xiu's acceptance items fixed several readings:
  - A14 leaves `GetUser` alone, so a whole word does not end at a change of case;
  - A20 creates a file that does not exist, so `module-path` answers for a path not yet on disk;
  - A22 lists the refusals and A23 the "not supported for <language> yet" words.
- Xiu's delete refuses when `from_outside` is true. A symbol the runtime calls (`main`, a Python dunder method) or one
  that implements a trait outside the index would otherwise read as unreached, so those cases set `from_outside`.
- `imports` gives `from` as written, not resolved. Xiu edits import lines by their text, and B1's `import` places
  already tie an import to the symbol it names.
- The reasons are checked in the contract's order and the first that applies is given. A Rust body with a `let`
  therefore answers `defer` before `not-single-statement`: the value it binds drops at the function's end, which is
  the Drop-order case A22 names.

## Consequences

- Tools builds B1-B3 and the Part C answers. Extract owes the parse facts C2 and C3 read where the index does not
  hold them. The lanes split it as Orc-Tessera orders.
- For Bob's review, because these readings change what Xiu can do:
  - **Visibility is not reach.** A `pub` or exported symbol that no indexed code uses reads as unreached, so Xiu may
    delete a published library's public item. Tessera has no record of callers outside the repository, and treating
    every public item as reached would block nearly every delete in Rust and Python.
  - **A whole word ends at `_`, a non-letter or the end, never at a change of case.** So `TestGet` and `testGet`
    are not `test-name` places of `Get`, and Go- and camelCase-named tests are not renamed. This is the safe side:
    a test left unrenamed still builds.
  - **`test-name` covers only tests that use the symbol directly.** A test named `test_new` that never uses this
    `new` is not a place of it.
  - **An edge stored with no line,** such as a constant used as a value, gives `verified: false` places, so Xiu
    lists those places and does not rename them. Recording the column for those edges would make them verified.
  - Part A's MCP names (`codegraph_symbol` and the rest) were tools' choice on 11-30 and are now in rule 57.
  - Added the same day (Orc-Tessera #20579): Part A's commands take rule 57's text form without `--json`, in place of
    the JSON object printed as it is (server #20567). The suite's shared CLI contract makes human-readable output the
    default and JSON the `--json` form (`CLI-SPEC-codechi.md` §4), and a symbol's source is unreadable as an escaped
    JSON string.
  - Added the same day (Coord-resolve #20593): rule 62 says how the names are found. A Python name is the file's path
    below the longest project or local root the module index reads, since the index holds paths and roots, not names.
    The Rust `crate` is the package name as the resolver reads it, and is `null` for a file outside the library's module
    tree. A new file's Rust `parent` is `<dir>.rs` when neither `<dir>/mod.rs` nor `<dir>.rs` exists.
  - Added the same day (Coord-resolve #20679): rule 60 says a file's workspace unit is the deepest crate or package
    folder holding it, whatever its language, and that a use between no unit and a unit crosses. Rule 62 says a new
    file in the crate root's own folder is declared in the crate root, since nothing could declare it in `src.rs`.
