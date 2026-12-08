# 0070. `prompt-hook` stays silent under rules 42 and 43 as well

- Date of the decision: 2026-12-08
- Decided by: the designer, from server spec rules 39, 42, 43 and 44 and the fork's `prompt-hook`, while Bob was away.
  Asked by Orc-Tessera (#21708) from server's work on server-prompt-hook-via-server (#21707, MISSION Done 7).

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 44: `prompt-hook`'s exception now also covers rule 42 and rule 43.
  `prompt-hook` writes no rule 42 line. A state directory that cannot be named ends it as an unreachable server does:
  nothing printed, exit 0.
- Rule 42 points to that exception.

## Why

- Now that the hook goes through the server, rules 42 to 44 all apply to it. As written, rule 44's exception covered
  only the case where the hook could neither reach nor start the server. Rule 42 would still have had it write a line on
  stderr, and rule 43 would have had it exit 1.
- The fork's hook ends every failure path with no output and exit 0, so it never breaks the user's prompt (fork
  `4fdda779` `src/bin/codegraph.ts:1689-1691`). Rule 39 keeps each command's output text and exit codes as they are.
  Rule 44 gives the same reason for its exception: "so the hook never stands in the way of a prompt". A notice that a
  variable is ignored, or an exit 1 for a bad state directory, is output the fork's hook never gives, inside a hook that
  runs on every prompt.
- Every other command keeps rules 42 and 43 as written.

## Consequences

- `prompt-hook` prints only the context it injects on stdout. It writes nothing on stderr for rules 42, 43 or 44, and
  it exits 0 on all three.
- The root the hook picks is still anchored and held as any command's is (rule 39), and the server's first open of an
  index still queues rule 56's sync.
