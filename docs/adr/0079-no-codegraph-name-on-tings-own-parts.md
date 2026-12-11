# 0079. No CodeGraph name on Ting's own parts

- Date of the decision: 2026-12-10
- Decided by: Bob, 2026-12-10 (creator #25156): "no CodeGraph name on Ting's own things", keeping the name "only
  where it means the other product: the parity tests that compare against upstream CodeGraph, the 80-session
  measurement, and ADRs that record history." The designer named the parts on Orc-Ting's and Coord-server's
  questions (#25164, #25190).
- Amends: 0073.

## What changed in the spec

- The server spec is `docs/SPEC-ting-server.md`, titled "Ting server spec"; every link under `docs/` points to it.
- Rule 0: the CLI-to-server methods are `ccting/cliCommand`, `ccting/cliToolCall`, `ccting/indexWrite`,
  `ccting/releaseProject` and `ccting/projectRegister`, and the notification `ccting/indexWriteEvent`.
- Rule 0: the hello lines' keys are `ccting` and `ccting_client`. A 0.1 server, which says `codegraph`, is not
  recognised and reads as unreachable.
- Rule 0: the CodeGraph name stays only where it means upstream CodeGraph: port-origin lines, parity, measurements
  against it, credits, and ADR history.

## Why

- 0073 renamed what users see; Bob's ruling carries the same to the spec's own name and Ting's internal protocol.
- A 0.1 server not being recognised costs nothing: there is no migration and 0.2 uses a new state folder, so the two
  never meet.
