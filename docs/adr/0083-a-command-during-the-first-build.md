# 0083. A command during the first build gives the building note

- Date of the decision: 2026-12-10
- Decided by: the designer, on Coord-server's question (#25470), while Bob was away.

## What changed in the spec

- Rule 39: a command on a root whose first build is in progress gives the same building note the MCP tools give, in
  place of `Ting not initialized`, with that answer's exit code. Every command answered on the control connection does
  this.

## Why

- The root was initialized and is being built; "not initialized" was untrue, and the CLI and the MCP tools gave two
  different answers to one state.
- The exit code is kept, so a script still sees that no answer was given.
