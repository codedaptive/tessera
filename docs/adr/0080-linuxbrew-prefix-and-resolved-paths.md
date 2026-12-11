# 0080. Linuxbrew's prefix is a package-manager prefix; the check compares resolved paths

- Date of the decision: 2026-12-10
- Decided by: the designer, on Coord-server's question (#25460), while Bob was away. It completes item 3's own intent
  ("a package manager's binary is used where it is").

## What changed in the spec

- SPEC-install item 3 lists Homebrew's default Linux prefix `/home/linuxbrew/.linuxbrew` beside `/opt/homebrew` and
  `/usr/local`. `~/.linuxbrew`, an unsupported alternate, is not listed.
- The check compares resolved paths (symlinks followed; the raw path when one does not resolve), by whole path
  components.

## Why

- Without it, `ccting install` copied a Linuxbrew binary into `~/.local/bin`, so the package manager's upgrades no
  longer reached the binary in use.
- Comparing raw paths missed a symlinked prefix; matching by string prefix would take `/usr/localx` for `/usr/local`.
