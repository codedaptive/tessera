# 0049. `ccting-botLink` is answered but never installed

- Date of the decision: 2026-12-03
- Decided by: the designer, from MISSION "Names", `SPEC-install-2026-11-18.md` item 4 and ADR 0036, while Bob was away

## What changed in the spec

- `SPEC-codegraph-server-2026-10-30.md`, rule 23, the `ccting-botLink` bullet now spells out the name.
  - The binary invoked by that name runs `botlink`, as `mootx01-botLink` runs mootx01's.
  - The name follows the command's name and runs nothing else.
  - Install places no such link. The name is for a caller that copies or links the binary under it.

## Why

The orchestrator read rule 23 against install item 4 and MISSION "Names" as a conflict (Orc #19649, server #19648). The bullet named an invocation name, while item 4 says install places no link and `ccting` is the one name. ADR 0036 had settled the point when the command was renamed: the botLink name takes the command's name and runs only `botlink`, so it is not a second name for the command. Rule 23 had not said so. It now does, and it says who makes the name, since install does not.

## Consequences

- No behaviour changes. The binary answers to `ccting-botLink`, and install places no link.
- Per ADR 0036, the program name in the code and the README is `ccting`. Code or README text that still says `tessera`, or that has install place a `tessera-botLink` or `ts` link, is out of date.
