# 0099. Grok Build's install record, foreign entries and failures

- Date of the decision: 2026-12-11
- Decided by: the designer, from `SPEC-install` items 10 and 12, while Bob was away. Asked by Coord-server (#25933)
  from server-install-grok-build.
- Amends: 0092.

## What changed in the spec

- `SPEC-install` item 9: install runs `grok mcp list` before `grok mcp add`, and a `ccting` entry its record does not
  name is left alone (item 10). A failed `grok mcp add` is reported with grok's error output, recorded as nothing, and
  the other steps go on. The record names the entry by name and scope.
- Item 12: a record from before Cursor was dropped still reads, with `cursor` as a retired harness whose recorded
  items uninstall removes.

## Why

- `grok mcp add` adds or replaces, so without the list it would overwrite an entry install did not place, which item
  10 forbids.
- Dropping the harness made an old record unreadable, which would leave uninstall unable to remove what an earlier
  install placed, which item 12 requires.
- A Grok MCP entry lives inside Grok's own config, with no path of its own to record.
