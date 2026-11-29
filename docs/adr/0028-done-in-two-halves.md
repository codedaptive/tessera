# 0028. Done has two halves: the core answers at least as fast, and the rest of the charter

- Date of the decision: 2026-11-28
- Decided by: Bob

## What changed in the spec

- `MISSION-tessera-2026-10-30.md`, "Done", rewritten.
  - First half: items 1 to 4 measure the core answers (where a name is defined, what calls it, what it calls, what a change reaches) and speed.
  - Second half: items 5 to 11 are the rest of Tessera's charter: MCP over HTTP, the overlay index, the command line through the server, search without `rg`, `ccvcslib`, Windows and the Xiu contract.
  - Tessera is finished when both halves are met.

## Why

Done rested on seven checks (D1 to D7) that the designer kept outside the spec. Since 2026-11-24, Tessera's charter (`~/dev_docs/forge-design/charters/CHARTER-ting.md`, "What is always true", item 6) makes CodeGraph the validation test for the core answers only: the same answers or better, at least as fast, and "what CodeGraph does beyond them is not a requirement". Each check went into the spec only if it measures a core answer or speed.

- **D1, same answers:** kept as item 1, narrowed to the core answers, with "better" allowed. Matching the fork's output text, status counts, index summary lines and JSON fields is dropped: none of those is a core answer.
- **D2, same behaviour:** kept as item 2. The scenarios now compare core answers after the change, not the fork's counts.
- **D3, languages:** kept as item 3, with the core answers compared. Porting the fork's own language tests is dropped: they test the fork's extraction output, not the core answers.
- **D4, every fork command runs:** dropped. Running the fork's other commands is not a core answer. The commands Tessera owes are in the server spec and in the second half.
- **D5, as shipped and speed:** kept as item 4. It is now "no more wall time than the fork's", the charter's "at least as fast", where it was "less wall time".
- **D6, validation green:** dropped. It is how the team checks its own work, not a measure of the product.
- **D7, a test guide for Bob:** dropped. It is a document, not a measure.

## Consequences

- Parity judges Done on the core answers and speed. A mismatch in output text alone no longer fails Done.
- Done now includes work that was planned after it: HTTP, the overlay, the command line through the server, search without `rg`, `ccvcslib`, Windows and the Xiu contract.
- The tokens-saved line, install, the slop receipt and the other items under "Beyond the fork" stay outside Done.
