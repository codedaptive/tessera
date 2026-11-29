# 0036. The command is `ccting`, with no second name

- Date of the decision: 2026-11-29
- Decided by: Bob (relayed by Designer-Model, #17913). Supersedes 0018.

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, "Names": the command is `ccting`, the binary's one name, with no link and no second name. The product keeps its name, and the MCP tool names do not change. "Install" and Done item 7 name `ccting`.
- `SPEC-install-2026-11-18.md`:
  - item 1 places `~/.local/bin/ccting`;
  - "The short name" becomes "The name": item 4 says `ccting` is the one name, and item 5, the clash check on `ts`, is removed;
  - items 6, 12, 13, 15 and 16 name `ccting` and drop the link.
- `SPEC-codegraph-server-2026-10-30.md`: rules 20, 21, 23, 32 and 39, and the lead-in to "The command line through the server", name `ccting`. Rule 23's botLink invocation name becomes `ccting-botLink`: it takes the command's name, as `mootx01-botLink` does. It runs only `botlink`, so it is not a second name for the command.
- `SPEC-slop-receipt-2026-11-02.md`: `ccting slop`.

## Why

Code Chi Ting's charter and the Xiu contract both name the command `ccting`. Rule 32 had kept `ts` and left the rename as a separate decision (0030), and the designer asked Bob (question `ts-ccting`). Bob: "rename the command to ccting, as the charter and the Xiu contract say; no second name."

## Consequences

- The binary, `ccting install` and `ccting uninstall`, the help text, the tests and the README change to the one name. The `ts` link and the `tessera` long name go. The botLink invocation name `tessera-botLink` becomes `ccting-botLink`.
- The config and state folders (`~/.config/tessera`, `~/.local/state/tessera`), the skill file `tessera`, the MCP entry `codegraph` and the tool names `codegraph_*` keep their names: Bob renamed the command only.
