# 0056. Portable by design; no runs on Windows or Linux

- Date of the decision: 2026-12-07
- Decided by: Bob, 2026-12-03, standing until he is back (creator #19867): stop all Windows and Linux proof work; no
  GitHub Actions runs, no waiting on gammaAI, no Windows test tasks. "It is possible to write code that works on
  Windows without a Windows box ... design good code, design good tests, be smart and the code will work." Applied to
  Done by creator on 12-07 (#20025): no Windows or Linux proof run is part of Done for any Code Chi tool. Written in
  by the designer.
- Supersedes: 0037.

## What changed in the mission

- `MISSION-tessera-2026-10-30.md`, Done item 10: Tessera builds and runs on Windows by design. Every call that only
  Unix has also has a Windows form, and every test is written to hold on every system. Review checks this. The
  `make windows-run` on gammaAI is no longer part of Done, and a defect found on Windows or Linux later is fixed
  forward.
- Done item 16: the fresh-clone run that meets it is on macOS only. Linux and Windows are met by design, as item 10
  says. The first two bullets (no path names one machine; the build fetches nothing private) are unchanged.
- "What it's built from", item 3: the kernel's grammars are named as "the kernel's own" rather than counted. The
  count of five went stale when extract moved the kernel (develop 6f1b5e525).

## Why

- Bob's word: Moot ships on Windows and Linux without testing there, and it works. Portability is a property of the
  code and its tests, checked in review. It is not a run to wait for.
- Mortar made the same change (its ADR 0045) on the same order.
- A clone that needs a private repo still fails on any system. That is why item 16 keeps its macOS fresh-clone run
  and its rule that the build fetches nothing private.

## Consequences

- Nothing in Done waits on gammaAI.
- The lanes keep writing portable code (Orc-Tessera's note to all, 12-03).
- Where the Moot Kits come from ("What it's built from", item 2) is unchanged here. It is a separate question for
  Bob.
