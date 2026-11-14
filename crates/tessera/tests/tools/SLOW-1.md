# SLOW-1: the tools zone's slow-tests follow-ups (slow#1, slow#3, slow#4, slow#5)

Work order tools-slow-1, 2026-11-14. A report for the designer. It changes no code and no tests.

**In short.** The minutes in these four flags are waiting time, not test time. Landing ran each zone's steps one after
another (each held `.cargo-gate.lock` in turn). Each step's minutes were counted from the moment the whole batch
started, so every step also counted the wait for all the steps before it. The tools zone's steps come last, so they
carry the largest numbers. In the landing runs, the three flagged dirs' own queue jobs took 5 to 22 s each. Measured
alone in this tree, their tests take 0.1 to 13 s (63.5 s when run one at a time). No test sleeps, and no test's
result depends on how long something takes.

## Measured

### The flags against the queue's own records

The queue's job files are `~/devlop/codeteam/run/queue/<ticket>.json`; the "ran" figures below are their `finished −
started`. The flags' figures come from `land/slow-tests.json` and from each work order's `stage2` rows in
`land/wo/<wo>.json`.

| | slow#1 | slow#3 | slow#4 | slow#5 |
|---|---|---|---|---|
| From | resolve-csproj-it, Stage 2, f0a6448416 | agent-a22316360dcd41823, Stage 5 recheck, 41c7923086 | agent-aed2e7d934920b196, Stage 2, a949684082 | resolve-csproj-rit, Stage 2, 19bcdaceee |
| State in slow-tests.json | dropped (orc) | dropped (orc) | dropped (orc) | **open** |
| Test steps | 33 | 35 | 37 (34 integration + 3 unit) | 44 |
| Listed total | 434.6 min | 1088.1 min | 963.1 min | 1335.3 min |
| Wall time, first job submitted to last job finished | 28.6 min (1713.8 s) | 58.5 min (3509.2 s) | 51.1 min (3068.9 s, integration batch) | 61.1 min (3668.6 s) |
| Sum of the jobs' own run time | **5.7 min (341.6 s)** | **11.6 min (695.0 s)** | **8.8 min (527.6 s)** | **8.0 min (481.8 s)** |
| Sum of the jobs' build-queue waits | 22.0 min (1318.6 s) | 46.1 min (2766.5 s) | 41.3 min (2479.4 s) + 2.2 min (130.9 s) for the unit batch | 51.3 min (3079.8 s) |
| Average queue jobs running machine-wide during the run | 6.3 | 7.1 | 7.1 | 7.0 |
| crates/tessera/tests/tools: listed / ran | 28.3 min / 20.0 s | 58.4 min / 18.9 s | 51.0 min / 22.4 s | 58.2 min / 19.6 s |
| crates/tool-suspects: listed / ran | 27.8 min / 5.2 s | 56.7 min / 9.8 s | 50.2 min / 7.9 s | 55.7 min / 8.0 s |
| crates/tool-orphans: listed / ran | not a step | 53.9 min / 12.6 s | 50.1 min / 7.3 s | 55.6 min / 6.1 s |
| crates/tool-blast: listed / ran | 27.6 min / 5.5 s | 52.9 min / 14.5 s | 48.4 min / 7.9 s | 54.4 min / 7.6 s |

The tickets for the "ran" figures: slow#1 20261114-140248-437c2f, -140235-92d846, -140225-36fe10; slow#3
20261114-165822-1c9997, -165650-ab8497, -165403-f66ab8, -165301-42dd66; slow#4 20261114-165900-155f90,
-165832-8b1c98, -165821-5f3d99, -165638-588624; slow#5 20261114-170333-6b924a, -170116-ea6984, -170106-21ff3c,
-165957-21fbdd.

### Each dir alone, in this tree

Measured through test-runner with `make zone-test-one`, one whole run per dir and group. `GROUP=integration` is the
group landing ran. Records are `.test-record-<id>.json` at the tree root.

| Command | Queue line | Build (`Finished … in`) | Tests (`finished in`) | Result | Record |
|---|---|---|---|---|---|
| `DIR=crates/tool-blast GROUP=integration` | queued 79 s, ran 46 s | 36.36 s | 0.63 s | 3 passed | b15b0d165e09 |
| `DIR=crates/tool-suspects GROUP=integration` | queued 44 s, ran 21 s | 12.29 s | 0.13 s | 6 passed | 9a077930026e |
| `DIR=crates/tessera/tests/tools GROUP=integration` | queued 260 s, ran 55 s | 34.96 s | 13.20 s | 198 passed, 2 ignored | 05e4a08f1175 |
| `DIR=crates/tool-orphans` (unit) | queued 110 s, ran 36 s | 26.72 s | 0.01 s | 198 passed | 3d3a37ddf0b5 |
| `DIR=crates/tool-orphans GROUP=integration` | queued 77 s, ran 9 s | 0.75 s | 0.69 s | 17 passed | 9d6a5bb73467 |

On this tree's first build, compiling takes longer than the tests do. tests/tools has the most test time, 13 s of
tests against 35 s of build.

### Per-test timing

The order's command, `CARGO_TEST_ARGS='-- -Z unstable-options --report-time'`, fails on this tree's stable toolchain
(1.95.0) with "the option `Z` is only accepted on the nightly compiler" (record cd0536e846da). Its fallback,
`--test-threads=1`, prints no per-test times (records 260b446086a2, 4f81f8d5093d, b2cd3808b6e9; tests/tools ran 57.09 s
on one thread). The per-test times below come from the same command with `RUSTC_BOOTSTRAP=1` in the environment
and `--test-threads=1` added. The variable also made cargo recompile (60 `Compiling` lines for tests/tools, 194 for
tool-orphans' unit run), so only the test times from those runs count. Records: 56d83a74997d (tests/tools),
1bc23278fba2 (tool-blast), 16ffc3ce16df (tool-suspects), 509832db466f (tool-orphans unit), 840adaf059a9
(tool-orphans integration).

## Where the time goes

1. **The flags count waiting time.** The tessera manifest wraps each landing step in
   `/usr/bin/lockf -k .cargo-gate.lock make … zone-test-one` (codeteam `teams/tessera.toml:161`). As a result, the
   steps that `codeteam-land`'s `step_results` starts together run one at a time, and each step is timed from the
   batch start. The flag subtracted only the step's own build-queue wait (`queued`). Each job in the queue records
   shows submission about 2 s after the previous job finished. A step's listed seconds therefore hold the run and
   the queue waits of every step before it. This is codeteam's D475 (Orc-Codeteam, 2026-11-14), which now counts
   each step's `ran` instead. slow#1, #3 and #4 were dropped for this reason (D476, `finding-drop`). slow#5 is still
   open. Its Stage 2 started at 16:05, before D475 reached the runner (about 16:50), and its rows have no `ran`
   field, so it carries the same error.
2. **Why the same dirs roughly doubled, from about 28 min (slow#1) to 50–58 min (slow#3/#4/#5).** The records
   point to the queue waits ahead of each step. They do not point to the tests:
   - The queue waits summed over a run were 22.0 min (slow#1) against 41–51 min (the later three), with the same 6–7
     queue jobs running machine-wide in every run. Single waits reached 503 s (watch-sync, slow#3) and 305 s
     (host-lock, slow#3). The later runs also had more steps (35, 37, 44 against 33), and each extra step adds its
     time to every step after it.
   - The jobs' own run time stayed small: 5.7 min, then 11.6, 8.8 and 8.0 min across all steps. The three dirs'
     own jobs went from 5–20 s to 6–22 s.
   - Cold compiles: none of these jobs ran long enough to hold one. A cold build of the tools dirs takes 12–36 s
     here (table above), and the landing jobs' entire run, build included, was 5–22 s.
   - Tests that grow with load: not seen. The tests/tools job ran 20.0, 18.9, 22.4 and 19.6 s across the four
     runs. No test in the four dirs calls `thread::sleep`. No test compares a measured time with a target. Each one
     ends on a result.
3. **What a tools job does cost when it runs.** A test-binary build that pulls in most of the workspace:
   `tests/tools/main.rs` names `env!("CARGO_BIN_EXE_tessera")` (`tool_fresh_served.rs:49`), so cargo builds the
   `tessera` binary before the target, and the target links `cli`, `index`, `server-core`, `store` and `search`.
   Then 13 s of tests (63.5 s on one thread). Most of those tests index a small repository through sync's
   `index_repo` into a real store and search sidecar on disk (`IndexedRepo::new`, `BlastRepo::index`), and some
   also run real `git` (`BlastRepo::git`).

## Per-test verdicts

"Kind" uses R-25 (`docs/RULINGS.md`; rule 11; S-147 amended): ZUT = the changed file only; ZIT = the rest of the
same zone, for real; RIT = across zones.

### crates/tessera/tests/tools (integration target `tools`; 197 timed tests summing 60.8 s on one thread, 24 under 0.1 s)

| # | Test | s | What costs | Kind as written | Verdict |
|---|---|---|---|---|---|
| 1 | `search_rank_oracle::fts_candidates_are_fts5s_rows_in_its_order_with_its_scores` | 5.80 | 400-row seeded corpus written to a real store and sidecar and to a real SQLite FTS5 table. 136 queries × 2 pages, each re-tokenizing candidates in the unoptimized profile | integration (real database); uses search plus store | defend: an oracle against SQLite itself, deterministic, no clock. fix: its `// slow: about 9 s` comment (`search_rank_oracle.rs:72`) uses a convention the zone-tests skill retired, and measures 5.8 s here |
| 2 | `search_fts5_oracle::code_points_tokenize_as_fts5_does` | 3.90 | about 330k code points, each tokenized by the port and by a real FTS5 table | integration (real SQLite); search only | defend: the sweep is the proof of the category and fold tables. fix: the same retired `// slow:` comment at `search_fts5_oracle.rs:129` |
| 3 | `tool_blast::a_base_is_read_from_its_merge_base_not_its_tip` | 1.34 | real `git` (a branch, three commits, checkouts), `index_repo`, real store | crosses zones (sync's indexer, store, server's tool call) | defend as integration; kind ZIT vs RIT: rule question 2 |
| 4 | `tool_nav::callers_of_a_shared_name_are_per_definition_and_file_narrows` | 0.90 | `IndexedRepo::new` (real index and store) | crosses zones | as #3 |
| 5 | `store_timing::three_level_callers_over_three_thousand_nodes` | 0.85 | writes 3,000 nodes and edges to a real store, then walks 1,110 callers | integration (real store) | defend: it prints its timings and asserts only the result (1,110 callers), so it is not a validation test despite its name |
| 6 | `search_rank_oracle::like_candidates_are_sqlites_like_rows_in_its_order` | 0.77 | the same oracle corpus, LIKE queries | integration | defend (as #1) |
| 7 | `tool_index_root::a_trusted_builder_session_refuses_an_index_above_a_nested_repository_and_opens_nothing` | 0.74 | real `git`, `index_repo` | crosses zones | as #3 |
| 8 | `tool_grep_root::nested_subproject_uses_nearest_index_in_bare_and_session_calls` | 0.74 | real `git`, real `rg` process, `index_repo` | crosses zones, plus an external process | as #3 |
| 9 | `tool_nav_rework::callers_and_impact_keep_outside_results_while_node_and_callees_ignore_focus` | 0.70 | `IndexedRepo::new` | crosses zones | as #3 |
| 10 | `tool_explore_session_bounds::a_session_keeps_the_four_most_recent_projects_and_drops_the_oldest` | 0.69 | five indexed repositories | crosses zones | as #3 |
| not timed | `tool_fresh_served::tools_fresh_through_the_real_builder_syncs_an_edit_before_the_answer` | | `serve_direct` with the real `tessera builder` process, which syncs an edit through a live session | tools, server and sync together, plus a spawned process | rule question 2: of everything here, this test is closest to a RIT. Its time line was interleaved with the builder's log, so it is not in the list |

### crates/tool-blast (`--lib integration::`, 3 tests)

| Test | s | What costs | Verdict |
|---|---|---|---|
| `blast_bare_call_and_builder_session_use_their_own_index_selection` | 0.68 | real git repository and store (`init_repo`, `Store::open_writer`) | defend: filed integration by its module (`blast_tool_call_tests.rs:45`) |
| `tool_fresh_route_session_syncs_index_root` | 0.49 | real repository and store; the sync is a recording fake | defend |
| `tool_fresh_route_bare_call_reports_read_only` | 0.31 | as above | defend |

### crates/tool-suspects (`--lib integration::`, 6 tests summing 0.57 s)

`tool_fresh_route_session_syncs_index_root` 0.25 s, `tool_fresh_route_bare_call_reports_read_only` 0.20 s, and four
`handle_suspects_tests::integration` tests at 0.017–0.036 s. Each one opens a real store on disk. Verdict for all:
defend. They are filed integration (`handle_suspects_tests.rs:10`) and are not slow.

### crates/tool-orphans

- Unit group: 198 tests sum to 0.030 s, and none takes over 0.003 s. Verdict: defend. These are fast ZUTs.
- Integration group: 17 tests sum to 2.02 s. The top six are `tool_fresh_route_session_syncs_index_root` 0.52,
  `tool_fresh_route_bare_call_reports_read_only` 0.36, `a_known_base_answers_the_report` 0.31,
  `a_missing_base_answers_the_required_guidance` 0.21, `an_unknown_base_answers_guidance_not_an_error` 0.19 and
  `a_non_string_format_answers_the_format_guidance` 0.14. The other 11 take under 0.1 s each. Each one uses a real
  repository, store or file tree. Verdict: defend.

No test in the four dirs is a slow ZUT, and none needs moving for speed.

## Rule questions for the designer

1. **The flag itself.** codeteam's D475 already fixed the measure; it is codeteam's, not a tools change. slow#5 is
   still open, on the old measure. Under D476, `land --fixes slow#1` is refused (slow#1 is dropped), so this order's
   landing line needs another id or none. Does the designer want slow#5 dropped by the same D476 path, or closed by
   this report?
2. **ZIT or RIT for `crates/tessera/tests/tools`.** `rules/product.md` places "integration tests that reach across
   crates" in `crates/tessera/tests/<lane>`, and almost every test there indexes through sync's `index_repo`, writes
   store's database and calls through server-core and cli's registry. R-25 defines a ZIT as staying "inside that zone
   only" and a RIT as testing "the interface between two zones", written by Nagatha. By R-25's wording, most of this
   folder is cross-zone. Is the lane folder the zone's ZITs (the product layer's reading), or are these RITs to hand
   to Nagatha? `tool_fresh_served` (a spawned builder process behind a live server session) is the clearest case.
3. **What landing runs.** For resolve-csproj-it, an orchestrator change that reached five zones, Stage 2 ran
   `GROUP=integration` on every crate and lane folder of all five zones: 33 steps, every reached zone's integration
   tests (`codeteam-land` `check_integration`, `test_folders`). Rule 11 / R-25 say that at landing "only the changed
   kit's interface tests and its direct callers' tests of it run" and that "a RIT run does not run ZITs". So the two
   differ: Stage 2 runs the reached zones' ZITs, and does not limit itself to the changed kit's interface tests.
   Which one should hold?
