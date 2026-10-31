# Parity harness

The harness for docs/MISSION "Done" 1 and 2: the same queries and the same scripted-edit scenarios run against
the TypeScript fork and against Tessera, and their answers must match. Today only the fork side runs; the Tessera
side answers "not built".

## The one command

From the repo root, in a codeteam shell (the normalise step runs through `make zone-test-one`):

    PARITY_WORK=<a folder outside the repo> tests/parity/bin/run-harness.sh

It builds the fork if needed, clones the pinned corpus, indexes it, answers every query, runs every scenario,
and writes the goldens to `tests/parity/golden/fork/`. About 8 minutes on an M-series Mac once the fork is built;
the first run also builds the fork (npm and the native kernel, about 4 minutes).

Needs: git, Node 20 or later with npm, a Rust toolchain (the fork's kernel), `lsof`. Disk: PARITY_WORK holds the
built fork (~1 GB), a corpus cache (~0.2 GB) and one run folder per side (~0.6 GB each, replaced by the next run).
PARITY_WORK defaults to `~/.cache/tessera-parity` (harness.conf).

Other forms:

    tests/parity/bin/run-harness.sh tessera        # Tessera's answers; today: "tessera: not built", exit 3
    tests/parity/bin/run-harness.sh --out DIR      # write the answer set elsewhere
    tests/parity/bin/run-harness.sh --only-queries # skip the scenarios
    tests/parity/bin/compare.sh [LEFT] [RIGHT]     # every difference, by tool and query (default: the fork's
                                                   # goldens against PARITY_WORK/answers/tessera)

## Pins (harness.conf)

- Fork: `FORK_SOURCE` at `FORK_COMMIT` = `f2b04c92`, cloned into `PARITY_WORK/fork` and built there.
- Corpus: `codedaptive/mootx01-ce` at `4e076e80da2779acfb84086b17f6173b0df5568e` (2,852 indexed files, Swift and
  Rust), cloned from `CORPUS_SOURCE` (a local clone) or `CORPUS_URL`.

## Layout

| Path | What |
|---|---|
| `bin/run-harness.sh` | the one command |
| `bin/compare.sh` | the comparer on two answer sets |
| `bin/prepare-fork.sh`, `bin/prepare-corpus.sh` | build the fork, cache the corpus (run-harness calls both) |
| `bin/lib.sh` | shell helpers shared by bin/ and scenarios/ |
| `tool/tool.sh` | the adapter: one command line over either tool (`fork`, `tessera`); its header lists the verbs |
| `tool/fork.sh`, `tool/tessera.sh`, `tool/mcp-call.mjs` | the two sides; one MCP call over stdio |
| `queries.tsv` | the query set (data) |
| `scenarios/*.sh` | the scripted-edit scenarios |
| `golden/fork/` | the fork's goldens: `<tool>/<id>.txt`, `index/build.txt`, `scenarios/<name>.txt` |
| `main.rs` and the other `.rs` files | the normaliser and the comparer, with their tests |

## The query set

`queries.tsv`, one query per line: tool, id, arguments. 58 queries over explore, node, search (the fork's
`query`), callers, callees, impact, files, status, grep, blast, orphans, suspects and checkpoint, with the
`--fresh` and `--checkpoint` variants of explore, node, search, callers, callees and impact. Each answer is the
CLI's stdout, then its stderr under `--- stderr ---` when there is any, then `--- exit <code> ---`.

## The scenarios

Each runs on its own throwaway corpus clone with its own state dir, through the adapter only, and prints a
transcript: the answers it asked for and yes/no verdicts on what it observed.

| Scenario | What it checks |
|---|---|
| `sync-after-edits` | an added symbol, a new file and a deleted file appear after `sync`; a later edit is seen by a `--fresh` query |
| `worktree-copy` | a new worktree's first MCP call copies the sibling's index (no cold build), then catches up its own edit; the sibling does not see it |
| `idle-close` | with a 2 s idle timeout the server closes an unused database, and reopens it on the next call |
| `builder-queue` | a sync sent while cold build X runs waits for X and ends before queued cold build Y starts |

Verdicts, not raw job lines: when a watcher sync lands is timing, so the transcript states the order facts the
spec fixes (SPEC 9-10) and nothing that moves between runs.

## What is normalised

One normaliser, `normalise_text.rs`, tested in `normalise_text_tests.rs`. Rules, in order:

1. ANSI colour codes and carriage returns are removed.
2. The run's own paths become tokens: `<RUN>` (the run folder, holding the corpus clone `<RUN>/repo` and the
   scenario folders), `<WORK>` (PARITY_WORK), `<FORK>` (the built fork), `<HOME>`; each in its given, physical and
   `/System/Volumes/Data` spelling.
3. ISO-8601 timestamps become `<TIME>`.
4. JSON numbers whose key ends in `Ms`, `Millis`, `Seconds`, `Bytes`, `Pid`/`pid` or `At` become `<N>`.
5. Durations after "in", "took", "waited" or "after" (`55.4s`, `1m 1s`) become `<DUR>`.
6. The database size in `status` (`DB Size:`, `**Database size:**`) becomes `<SIZE>`.
7. Pids in prose (`pid 81234`, `PID=77`) become `<PID>`.
8. Other temp dirs (`/var/folders/...`, `/tmp/...`) become `<TMP>`.
9. Trailing blanks go; the text ends in exactly one newline.

Ordering is not normalised: the order of results is part of an answer, and two runs of the fork give the same
order. Running the one command twice gives byte-identical goldens (checked with `diff -r` on two full runs).

## The golden set

Kept in the repo when the whole set is at most 2 MB and no answer is over 256 KB; past either, it moves out of
the repo with a fetch script. The fork's set is 63 answers, 290 KB in all, the largest 31 KB, so it lives in
`golden/fork/` and there is no fetch script. (A blast in JSON from the far base alone was 0.6 MB, which is why the
JSON blast query uses the near base.)

## Tests

    make zone-test-one DIR=tests/parity

runs the normaliser and comparer tests (hand-made answer sets: identical, one differing, missing on either side,
extra). They need neither the fork nor the network. The two ignored tests, `harness_normalise` and
`harness_compare`, are the harness's own steps, run by `bin/run-harness.sh` and `bin/compare.sh`.
