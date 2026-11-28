# 0021. Each tool installs itself the same way, modelled on mootx01 install

- Date of the decision: 2026-11-18
- Decided by: Bob
- Formerly RULINGS.md R-30

## What changed in the spec

- `SPEC-install-2026-11-18.md`, the whole document: where things go, the short name, harness wiring, uninstall and `--version`.
- `MISSION-tessera-2026-10-30.md`, "Beyond the fork", Install, and "Left out": Tessera installs itself, and the fork's installer stays out.

## Why

One way to install every team tool, with no root, and with harness wiring as a choice.

## Consequences

- The state directory default and the `--version` line differ from the fork; each is a known difference.
- Not chosen: no installer; the fork's installer.
