# 0090. The tokens-saved log lives in the state directory

- Date of the decision: 2026-12-11
- Decided by: the designer, from `SPEC-install-2026-11-18.md` item 2 and server spec rules 21 and 28, while Bob was
  away. Asked by Coord-server (#25899) from server-tokens-saved-host-b.

## What changed in the spec

- Rule 28: `savings.jsonl` is in the state directory, `CCTING_STATE_DIR` when it is set and otherwise
  `~/.local/state/ccting`. Rule 25's `sessions/<key>.keys` files are there too.
- Rule 27: the config file is under `$XDG_CONFIG_HOME` when that is set.

## Why

- Rule 28 named the home path outright, so every test and validation run, which sets only `CCTING_STATE_DIR`, would
  have written the user's real log.
- `SPEC-install` item 2 already puts state and config under the XDG folders and lets `CCTING_STATE_DIR` override the
  state folder; the tokens-saved files now follow the same resolver.
- `botlink` is a CLI path, so its session key is `CODETEAM_SESSION` (rule 28), carried over HTTP as `Ccting-Session`
  (rule 21). That needed no new text.
