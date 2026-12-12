# 0093. `install.sh` fetches a pinned minisign when none is installed

- Date of the decision: 2026-12-11
- Decided by: Bob, via creator #25846 (Grok Bot's finding 6), which Bob put on the list. Spec text by the designer.

## What changed in the spec

- New `SPEC-install` item 18: `install.sh` always checks the release's minisign signature. When `minisign` is not
  installed, it fetches jedisct1/minisign 0.12 for the platform, checks the SHA-256 fixed in the script, and uses that
  copy from its temporary folder. If the fetch or the hash fails, it stops and names how to install minisign.

## Why

- An outside agent's install on a fresh Linux box stopped at "minisign is required". Failing closed is right, but
  most machines have no minisign, so the first run failed for nearly everyone.
- Wuji's `install.sh` already does this and keeps the check: the copy is pinned by hash, so it is no weaker than an
  installed one.
