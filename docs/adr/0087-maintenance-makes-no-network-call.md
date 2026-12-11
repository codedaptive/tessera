# 0087. Maintenance makes no network call

- Date of the decision: 2026-12-11
- Decided by: Bob's review loop, round 3 (creator #25578, required): "That is code: remove it from what users run."
  The designer wrote the spec text while Bob was away.
- Amends: 0013 (the daily maintenance window).

## What changed in the spec

- Rule 17: the step "Noting when a newer Moot Kit release is published" is removed. The build no longer records
  each Kit's checkout path, and maintenance no longer lists the tags on those checkouts' `origin`.
- Rule 17 now says maintenance reaches nothing outside the machine and the server reads no Kit checkout path
  recorded at build time. Rechecking `docs/MOOT-KIT-ISSUES.md` at a new Moot release stays the team's work, as the MISSION
  says.

## Why

- Four of eight outside reviewers of the README flagged the step: build-machine paths baked into the binary, and
  a `git ls-remote` call nobody asked for, run on every user's machine.
- The check serves the team that builds Ting, not the people who run it.
