# 0076. Ting always records its tokens-saved estimates, and `ccting stats` reports them

- Date of the decision: 2026-12-10
- Decided by: Bob, 2026-12-10 (creator #24793, #24794): "the report goes in the tool's 'stats' command (add 'stats'
  where the tool has none; no separate 'saved' command)"; "the tool always records its tokens-saved estimates on the
  machine, whatever the setting"; "the on/off setting only decides whether the savings line is printed in the output;
  it never stops the recording." Asked of the designer by Orc-Ting (#24795).
- Amends: 0074 and 0075 (the log and its session rule).

## What changed in the spec

- Rule 25: with no session key, once-per-session credit is per MCP session (or per CLI command), held in memory.
- Rule 27: the switch decides only whether the line prints.
- Rule 28: every answer with a baseline is recorded, with or without a session key (`"session":""` when none).
- Rule 31 (new): `ccting stats [--since <duration>] [--json]`, per repository and total, labelled as estimates.

## Why

- A report that works "whether the line is on or off" needs a record kept whatever the switch.
- Ting had no `stats` command, so it gains one.
- Ships with the line, in 0.2.1.
