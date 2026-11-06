# Parity harness

The harness for docs/MISSION "Done" 1 and 2: the same queries and the same scripted-edit scenarios run against
the TypeScript fork and against Tessera, and their answers must match. Today only the fork side runs; the Tessera
side answers "not built".

## The one command

From the repo root, in a codeteam shell (the normalise step runs through `make zone-test-one`):

    PARITY_WORK=<a folder outside the repo> crates/tessera/tests/parity/bin/run-harness.sh

It builds the fork if needed, clones the pinned corpus, indexes it, answers every query, runs every scenario,
and writes the goldens to `crates/tessera/tests/parity/golden/fork/`. About 8 minutes on an M-series Mac once the fork is built;
the first run also builds the fork (npm and the native kernel, about 4 minutes).

Needs: git, Node 20 or later with npm, a Rust toolchain (the fork's kernel), `lsof`. Disk: PARITY_WORK holds the
built fork (~1 GB), a corpus cache (~0.2 GB) and one run folder per side (~0.6 GB each, replaced by the next run).
PARITY_WORK defaults to `~/.cache/tessera-parity` (harness.conf).

Other forms:

    crates/tessera/tests/parity/bin/run-harness.sh tessera        # Tessera's answers; today: "tessera: not built", exit 3
    crates/tessera/tests/parity/bin/run-harness.sh --out DIR      # write the answer set elsewhere
    crates/tessera/tests/parity/bin/run-harness.sh --only-queries # skip the scenarios
    crates/tessera/tests/parity/bin/compare.sh [LEFT] [RIGHT]     # every difference, by tool and query (default: the fork's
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
| `bin/lang-harness.sh`, `bin/lang-fetch.sh`, `bin/lang-lib.sh` | the language-sample run, its fetch, their helpers |
| `samples.tsv`, `lang-symbols.tsv`, `lang-queries.tsv` | the samples, their symbols, their query set (data) |
| `correct/<language>.tsv` | hand-checked correct answers (Swift, Rust, Objective-C) |
| `known-differences.tsv` | the R-1 list the normaliser and comparer read |
| `golden/lang/` | the fork's language goldens that fit; `outside.tsv` hashes the rest |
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

## Known differences (R-1)

`known-differences.tsv` is Orc-Tessera's table of differences caused only by the kernel or by a ruling
(docs/RULINGS.md R-1), as data. Each row is handled one of two ways (`known_difference.rs`):

- `normalise:<from>=><to>`: the normaliser maps Tessera's spelling to the fork's in Tessera's answers only
  (`PARITY_SIDE=tessera`), after the run's paths: row 1, the program name in command hints (`tessera ` to
  `codegraph `), and row 5, the index file name (`tessera.db` to `codegraph.db`). An answer that differs only there
  compares equal. Row 1 maps only `tessera` followed by a space (every command hint's form), anywhere in the
  answer; other spellings stay differences until Tessera's real output shows what the row must cover.
- `answers:<tool/query@language>,...`: the comparer (`bin/compare.sh`, `bin/lang-harness.sh tessera`) reports a
  difference in a matching answer as `KNOWN (#<row> <reason>)`, not as a failure. Rows 2 to 4 and 6 name known causes and
  match no answer yet (`answers:-`); a lane fills the patterns when Tessera's answers show where they land.

A difference no row covers is a failure. `bin/compare.sh` compares the mootx01-ce set as language `corpus`
(`PARITY_LANGUAGE` overrides it).

## Language samples

R-5 (docs/RULINGS.md): every language the fork supports is also run on a public sample repo. `samples.tsv` lists
one per language of the fork's `LANGUAGES` (`src/types.ts` at `f2b04c92`, minus `unknown`): 41 rows, each with
repo URL, pinned commit, license, size and why it exercises the language. Every URL, commit and license was read
from GitHub; tsx/jsx share `pmndrs/zustand` and yaml/twig share `symfony/demo`.

### The one command

    PARITY_WORK=<a folder outside the repo> crates/tessera/tests/parity/bin/lang-harness.sh --fetch

fetches every sample under `LANG_TEST_DIR` (skipping one already at its commit), builds the fork if needed, runs the
query set per language and writes the fork's goldens. Other forms:

    crates/tessera/tests/parity/bin/lang-fetch.sh [language...]              # fetch only
    crates/tessera/tests/parity/bin/lang-harness.sh [language...]            # run without fetching
    crates/tessera/tests/parity/bin/lang-harness.sh tessera [language...]    # Tessera against the goldens; today "not built", exit 3

`LANG_TEST_DIR` (harness.conf; default `/Volumes/llm_models/lang_test`, the environment overrides it) holds one
shallow checkout per repo, `<owner>__<repo>`, and the goldens too large for the repo. Only `lang-fetch.sh` creates
it. The samples take about 115 MB there, the outside goldens about 11 MB. With the fork built, the whole run takes
29 to 42 minutes on an M-series Mac (two runs; under a minute per language: 42 to 45 CLI calls, each a Node start);
the run folders under `PARITY_WORK/runs/lang-<side>/` (about 0.3 GB) are replaced by the next run.

### Skipped is not passed

Each language ends PASSED, FAILED or SKIPPED (`judge_lang_run.rs`), and the run ends with
`lang-samples: <p> passed, <f> failed, <s> skipped (<n> languages)`. SKIPPED: `LANG_TEST_DIR` does not exist, or
the sample is not at its commit; nothing was checked, so it never counts as passed. FAILED: the index build
failed; the sample indexes to an empty graph, or its language (`indexed_as` in `lang-symbols.tsv`; cfquery is
carried by cfml files) is not among the indexed languages; a correct answer is not shown; or (Tessera's side) a
difference the R-1 list does not cover. The run exits non-zero when any language failed.

### Queries per language

`lang-queries.tsv` is the query set of `queries.tsv` (same tools, same `--fresh`/`--checkpoint` variants) with the
corpus's symbols replaced by `{TYPE}`, `{FUNC}`, `{FILE}` and `{DIR}`; `lang-symbols.tsv` fills them per language with
symbols chosen from the sample (indexed with the fork, then read in the source). Rows naming one language add its
correct-answer queries. Impact runs at depth 1 and grep inside `{DIR}`, so a small sample's answers do not repeat
the whole sample.

### Language goldens

Per language, `golden/lang/<language>/` holds the set when it is at most 48 KB (`LANG_GOLDEN_MAX_KB`) and no
answer is over 256 KB, which keeps the in-repo total under the 2 MB rule above for all 41 languages (41 x 48 KB).
A larger set is written to `LANG_TEST_DIR/golden/<language>/` and its hash (one sha256 over every answer's path
and bytes) to `golden/lang/outside.tsv`. There is no remote copy to download: the fork's run is the fetch (run
`lang-harness.sh <language>` to rebuild one), and `lang-harness.sh tessera` compares only against an outside set
whose hash matches the recorded one. Today every language's set is over 48 KB (60 to 296 KB, 6.3 MB in all; the
JSON impact and callees answers are most of it), so all 41 live outside and `golden/lang/` holds `outside.tsv`.

### Correct answers

Parity alone passes a bug both tools share, so for Swift, Rust and Objective-C (the languages we fix ourselves,
R-5) `correct/<language>.tsv` lists facts checked by reading the sample's source: a call that must resolve to a
given definition, a symbol that must exist. Each row names a JSON answer, a key, and `field=value` pairs some
object under that key must carry (`correct_answer.rs`). `check_correct_answers.rs` checks them against any tool's
answer set; the language run does it on every answered set, the fork's included.

## Tests

    make zone-test-one DIR=crates/tessera/tests/parity

runs the normaliser and comparer tests (hand-made answer sets: identical, one differing, missing on either side,
extra), the R-1 list (rows read, normalised rows compare equal, listed answers reported as known, others failing),
the language judge and summary (skipped never passed, empty graph failing), and the correct-answer checker
(pass, wrong target, missing symbol). They need neither the fork nor the network. The ignored tests
`harness_normalise`, `harness_compare` and `harness_lang` are the harness's own steps, run by `bin/run-harness.sh`,
`bin/compare.sh` and `bin/lang-harness.sh`.
