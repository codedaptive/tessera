# Rulings

Bob's rulings, numbered, never renumbered. Each: question, answer, reason, what was not chosen.

Since branch flow v5 (codeteam R-18 and R-19, Bob, 2026-11-08), the older words below read as their v5 counterparts:
"on exchange" means on integration, through a landing; a "feature" Kong reviews is a work order's landing;
"push up" and "integrate" mean `codeteam-land land`; "READY" means Kong's `land` verdict. Codeteam's R-numbers are
its own: Tessera's R-18 is still the reference pin below.

## R-1. Kernel-only differences do not fail the parity test (Bob, 2026-10-31)
- Question: at the Done gate (MISSION:47), do answer differences caused only by the fork's kernel fixes not yet merged upstream count as parity failures?
- Answer: no. Each is listed as a known difference; Tessera replaces the fork only after those fixes are merged upstream and pulled into `kernel/`.
- Reason: aim at where both tools end up (upstream with the fixes merged), not at where the fork is stopped now; MISSION:32-36 requires upstream's kernel, unchanged.
- Not chosen: failing parity on them; taking the fork's kernel instead of upstream's.

## R-2. Tessera uses its own database format, built on Moot's libraries (Bob, 2026-10-31)
- Question: must Tessera read and write CodeGraph's index files (MISSION "What it must match" 3)?
- Answer: no. Tessera has its own database format on PersistenceKit; parity compares answers, not files.
- Reason: the index files are disposable caches (9 on this machine, 9 MB to 666 MB, 8 of them created the day before), and our own libraries make the Swift port and Forge integration easier.
- Not chosen: CodeGraph's schema through plain rusqlite with PersistenceKit only for a sidecar file.

## R-3. Moot code comes from the published Moot library repos (Bob, 2026-10-31)
- Question: which Moot code and commit do the Kit dependencies use?
- Answer: the published repos under `~/devlop/published-moot-libs` (PersistenceKit and QueueKit in `moot-system`, CorpusKit in `moot-memory`), at their current release, v1.1.0 on branch `1.1.x`, kept up to date.
- Reason: Moot is being rewritten, but its published interface has been stable across versions.
- Not chosen: fulcrum's pin of mootx01-ee (53c62ab074); a pin of the in-progress moot repo.
- Overridden by R-29 (2026-11-17) for the Moot Kits Tessera uses: PersistenceKit, QueueKit, CorpusKit and the convergence-kit patch move together (S-181). They are pinned to one mootx01-ee develop/1.1.x rev until Moot publishes what Tessera uses.

## R-4. Tessera's MCP server gets botLink (Bob, 2026-10-31)
- Question: does Tessera offer a one-shot command path for agents that cannot hold an MCP connection (cloud agents such as Grok Bot)?
- Answer: yes. `tessera botlink` (also invoked as `tessera-botLink`) with `ping`, `list`, `call` and `rpc`, behaving as mootx01's botLink (mootx01-ee `docs/specs/MOOTX01_BOTLINK_SPEC.md`, `apps/mootx01/rust/src/commands/botlink.rs`): one process per MCP operation, JSON on stdout only, local only, talking to the one Tessera server on the machine.
- Reason: cloud sandbox agents will do coding and design work; a cloud agent such as Grok Bot gains most from the graph tools (blast radius, callers, impact, explore) over a codebase it cannot index itself. The agents that reach Moot through botLink reach Tessera the same way.
- Not chosen: MCP clients only.

## R-5. Every language is proved against our TypeScript fork on public sample repos; we fix only Swift, Rust and Apple languages (Bob, 2026-10-31)
- Question: when must the 21 languages outside the kernel work, and how is each proved, given mootx01-ce (the Done test) uses only yaml and xml of them?
- Answer:
  - All of CodeGraph's languages work before Tessera replaces the fork.
  - Each is proved two ways: the fork's own tests for that language, ported; and a parity run on a public sample repo per language (permissive license, modest size, pinned to a commit), checked out under a location set by a variable, `/Volumes/llm_models/lang_test` on this machine. A missing location is reported as skipped, never as a pass.
  - The reference is our TypeScript fork (team-codegraph), because it carries the fixes we are feeding upstream. When the fork is abandoned (upstream has absorbed our fixes, or Tessera alone is used), the reference becomes upstream's official release.
  - A bug found in another language is reported to the CodeGraph project to fix; Tessera matches the fork there. We improve and fix only Swift, Rust and Apple-related languages (Objective-C), and those also get checks for correct answers, since parity alone passes a bug both tools share.
- Reason: real code catches what thin unit tests miss; one compare method for all; fixes go upstream (R-1's "meet at the destination").
- Not chosen: proving only on mootx01-ce; fixing every language ourselves; comparing against upstream now.

## R-6. Moot Kit problems are listed and worked around, not patched (Bob, 2026-10-31)
- Question: who changes PersistenceKit for the four problems the store lane found (page cache, batch insert, read-only open, failed-COMMIT bug)?
- Answer: nobody now. Each goes on the list in `docs/MOOT-KIT-ISSUES.md` and Tessera works around it. At each new Moot release the list is rechecked; a fixed problem is closed and its workaround removed.
- Reason: Moot has many updates coming; patching a library mid-rewrite is wasted work.
- Not chosen: patching the published library ourselves; filing requests and waiting on them.

## R-7. `main` is pushed to origin after each promote, as a backup (Bob, 2026-11-02)
- Question: `main` was held unpushed (56 commits ahead of `origin/main` at 40da120) for Bob to ship; who pushes, and when?
- Answer: anyone who promotes pushes `main` to `origin` right after; the designer may push too. Plain fast-forward pushes only (global rule 1: no force push).
- Reason: `codedaptive/tessera` is private; a push is a backup to GitHub, not a release.
- Not chosen: holding `main` for Bob to ship.

## R-8. objc, arkts and cfml are taken on, their grammar C vendored in the repo (Bob, 2026-11-02)
- Question: grammar-languages question 4 (Orc-Tessera's `reports/grammar-languages-open-questions.md`:38-40): the objc, arkts and cfml grammars are 24 to 43 MB each; are they built, and are they vendored or fetched?
- Answer: they are built, like every other language (R-5). Their grammar C is vendored in the repo as the other grammars are (question 2), at the pins question 2 names. They stay last in extract's grammar order, cfml last of all.
- Reason: R-5 requires all of CodeGraph's languages before replacement; the repo is private and the size is acceptable.
- Not chosen: fetching the grammar C at build time; leaving the three out.

## R-9. The slop receipt is approved and built last (Bob, 2026-11-02)
- Question: is `docs/SPEC-slop-receipt-2026-11-02.md` (erosion, verbosity, clones, `slop <path> [--base]`, `make slop-check`) part of Tessera, and when?
- Answer: yes, as the spec says, with its proposed send-back bound as the defaults. It is the last thing built: after every other piece of work in the mission. It is not one of the Done conditions (MISSION "Done" 1-3).
- Reason: it measures the change, and it reads the same walk parity is still proving; built last, it measures a settled tool.
- Not chosen: building it alongside the rewrite; leaving it out.

## R-10. A file does one discrete thing, at about 150 lines of code; comments excluded, a wrapped statement counts once (Bob, 2026-11-03)
- Question: Q-1 (Kong's K-10 on tools-explore): does the charter's 150-line limit (CHARTER:34) count lines as written or as rustfmt lays them out, and are older files over it split now?
- Answer:
  - A source file does one discrete thing, small enough that updating or maintaining that thing fits in one context read.
  - About 150 lines of code is the rough ceiling for that, not a gate. Comments and blank lines do not count. A single statement wrapped over several lines (a long string literal, a long signature) is one line of code however it is laid out.
  - Count after rustfmt in its default settings, since that is how a reader sees the file, with the wrapped-statement rule on top.
  - Kong judges the objective: a file that packs a 300-line function into 49 lines of 600 characters fails because it is not one small readable thing, not because of the count.
  - The eight older files over the old count split when their lane next changes them. Test-support fixtures stay exempt. No line count in the push gate.
  - S-32 is replaced by this; CHARTER:34-36 amended to match.
- Reason: the charter exists so a maintainer reads a whole discrete thing in one pass; the count is a proxy for that, judged at review, not enforced by a gate.
- Not chosen: physical lines as written (rewards packing); rustfmt's raw line count with comments (S-32, interim); comments included (CHARTER:34 as first written); a line count in the push gate.

## R-11. Nothing goes to Bob until Tessera matches the fork; the fork's code decides (Bob, 2026-11-04)
- Question: what does the team bring to Bob before Done (MISSION:45-49)?
- Answer:
  - Nothing. Until Tessera compiles and gives the fork's answers (Done 1-3), the team makes every choice.
  - The fork's code decides behaviour. What the fork does, Tessera does, odd edges included (S-45's NaN flags are the model).
  - Where another requirement of the mission (upstream's kernel, the Moot Kits, the charter) cannot be met by copying the fork, the team takes the route that keeps the fork's answers, records it (`team/settled.md`, `docs/MOOT-KIT-ISSUES.md` under R-6, a known difference under R-1) and goes on.
  - What the documents and the fork leave open: Orc-Tessera decides, as it does now; anything that reaches the designer, the designer decides by the documents and common sense, recorded in `team/settled.md`. `team/questions.md` stays empty.
  - A choice that would change a governing document (the mission, the charter, a spec) is not made. The team works within the documents as written, and the proposed change goes on the designer's after-parity list (`design/Designer-Tessera/ledger/reports/after-parity.md`), for Bob once Done is met.
- Reason: Tessera is a port; the reference program answers almost every question, and Bob's judgment is worth most once there is a working program to judge.
- Not chosen: bringing house, Kit and counting choices to Bob as they arise (as R-3, R-6, R-7, R-8 and R-10 did); a periodic batch of questions.

## R-12. PersistenceKit carries the whole store; no `rusqlite` in production code (Bob, 2026-11-04)
- Question: may the store reach past PersistenceKit to SQLite (`rusqlite`) where the Kit lacks a mechanism the fork uses (S-19 and its amendment, S-46; `docs/MOOT-KIT-ISSUES.md` 17-18)?
- Answer:
  - No. PersistenceKit can do everything Tessera needs; every database access in production code goes through it.
  - What must match is the fork's answers and behaviour (R-2, MISSION "Done" 1-2), not its mechanisms. A read-only `sqlite_master` probe, a WAL-header read, a PASSIVE checkpoint, `journal_size_limit`, a `data_version` memo key or a page-cache size is not an answer; the store gets the same answer through the Kit's surface (`Storage`, `RowStore`, `DatasetStore`, `StorageIntrospection`, `transaction`, `perform_maintenance`, `current_schema_version_for`).
  - S-19 (with its amendment) and S-46 are withdrawn: the store reworks `probe_schema` and `probe_wal` onto the Kit, `checkpoint_wal` is not built, and `rusqlite` returns to dev-dependencies (test oracles and fixture-making only).
  - A lane that believes the Kit cannot give an answer reads the Kit through first and names the answer at stake (tool, input, the fork's output), not a missing mechanism. Kit bugs (MOOT-KIT-ISSUES 4) are still worked around inside the Kit under R-6.
- Reason: the gaps were in our reading of the Kit, not in the Kit (`design/Designer-Tessera/ledger/reports/persistencekit-everything.md`); copying the fork's SQL tricks rebuilds the dependency R-2 chose to leave.
- Not chosen: narrow `rusqlite` side doors, one file each (S-19, S-46); asking Moot for per-connection pragmas or a standalone checkpoint.

## R-13. Standing rule: all work flows through the Moot Kits; no side doors (Bob, 2026-11-04)
- Question: what does a lane do when it believes a Moot Kit (PersistenceKit, QueueKit, CorpusKit, or any other) cannot do something it needs?
- Answer:
  - A Kit that "can't do something" almost always means its code was not read. Before a lane says so, it reads the Kit's source and its docs (`AGENT_MAP.md`, `DETAILS.md`) and names the answer at stake (tool, input, the fork's output), not a missing mechanism.
  - All work in a Kit's domain flows through that Kit's public surface: the index store through PersistenceKit, the builder queue through QueueKit, search through CorpusKit.
  - No side doors: no direct SQLite or other engine access beside a Kit, no reading or writing a Kit's own tables or files behind its API, no second implementation beside the Kit of what the Kit does.
  - R-6 stands for real Kit bugs (listed in `docs/MOOT-KIT-ISSUES.md`, never patched), but a workaround now stays inside the Kit's API.
  - Tessera builds against the published release (R-3), which is older than Moot's `develop/1.1.x`. A Kit problem that survives a reading of the source goes to the Moot team's Backporter (Orc-Tessera asks) to check whether the newer version has fixed it; its answer (fixed, the commit, when it reaches the published release; or not fixed) is recorded in the entry. (Bob, 2026-11-04, added the same night.)
  - Every open entry in `docs/MOOT-KIT-ISSUES.md` is rechecked by the lane that filed it against the Kit's source; an entry that is a misreading is closed, and a workaround that goes around a Kit is reworked onto it. R-12 is this rule applied to PersistenceKit.
- Reason: Tessera is built on the Moot Kits (MISSION:38) so that it shares one tested foundation with Moot and ports to Swift with it; a side door is a second foundation nobody tested, and R-12 showed our listed gaps were our misreadings.
- Not chosen: side doors one file each, approved case by case (S-19, S-46); trusting a lane's "the Kit can't" without the Kit's source cited.

## R-14. The builder queue's done rows are cleaned through a stub seam until QueueKit's drain call arrives (Bob, 2026-11-04)
- Question: QueueKit has no call that deletes done rows, in v1.1.0 or on develop (Backporter, moot #8741); `prune_done` deleted them behind the Kit's API (S-53). What does sync do meanwhile?
- Answer:
  - QueueKit will get a drain call. Until it does, sync keeps one cleanup function, called on launch and nightly, whose body is a no-op stub: it deletes nothing and touches no Kit table.
  - When the Kit's drain call is published, the stub's body calls it; no caller changes.
  - The nightly call is the server's: the machine server never stops for being idle (`src/server/daemon/daemon.rs:11-14`), so it runs the nightly timer and asks the builder, the only writer (server spec 9), to do the cleanup; "on launch" is the server's start, which also catches a night missed while the machine was off. (Bob, 2026-11-04, added the same day.)
  - `prune_done`'s deletion through `RowStore` goes (R-13). Done rows accumulate meanwhile; a production version may be tested without the cleanup.
- Reason: the cleanup is not needed for a while, and a seam in place now means taking the Kit's call later is a one-function change.
- Not chosen: an R-13 exception for `prune_done`; discarding and recreating the queue file (S-53's fallback).

## R-15. The server runs a daily maintenance window (Bob, 2026-11-04)
- Question: the machine server never stops for being idle (`src/server/daemon/daemon.rs:11-14`); should it do proactive upkeep, and how is "nightly" defined on a machine that sleeps?
- Answer: yes, as server spec items 15-18: due every 24 hours, run at the first 30 minutes with no client calls (and at server start when overdue), and run anyway at 48 hours when no quiet spell comes; done by the builder at the lowest priority; queue cleanup, WAL TRUNCATE checkpoints, removal of gone worktrees' indexes, pinned worktrees brought current, a Kit release check; a record of each window in the state directory, kept out of tool answers until parity.
- Reason: the server is the one process that is up whenever the machine is in use; doing upkeep ahead of need keeps the first call of the day fast and the disk tidy.
- Not chosen: a wall-clock nightly time (a sleeping laptop never runs it); maintenance at normal builder priority (it would delay a morning sync); a line in `codegraph_status` now (it would break Done 1); waiting until after parity (Bob: build it now).

## R-16. Kong runs the full test runs (Bob, 2026-11-04) — WITHDRAWN, replaced by R-17
- Question: who runs the whole suite (`make zone-test`) and the end-to-end smoke run (init a real repo, then status, search and callers through botlink)? `product.md:27` gives the whole suite to the orchestrator alone, and nobody ran the binary end to end until the designer's smoke run found init wedging (BUG #5374, `design/Designer-Tessera/ledger/reports/smoke-2026-11-04.md`).
- Answer: Kong. On exchange, each feature Kong reviews gets the whole suite and the smoke run at its tip, and the records go in Kong's review; a red suite or a failed smoke run is a finding like any other. The orchestrator stops running the whole suite and reads Kong's records at the merge gate.
- Reason: Kong already looks at every feature on exchange, so the run that proves the merged product works belongs at the same seat; the per-piece tests (6049 green) did not catch a product that wedges.
- Not chosen: the orchestrator keeping the run (it routes and gates; a long run in its turn stalls routing); the smoke run as a separate canary seat (one more session for one command); leads running the whole suite (they see one lane, not the merged product).
- Note: `product.md:27` ("orchestrator only") is harness text and still says the old thing; Bob changes it.

## R-17. The orchestrator runs the whole suite, as product.md says; Kong reviews features (Bob, 2026-11-04)
- Question: R-16 moved the whole suite to Kong; `product.md:27` already gives it to the orchestrator ("Whole suite (orchestrator only, merged result) | `make zone-test`"), and the general log shows no orchestrator run of it.
- Answer: the orchestrator runs `make zone-test` and the end-to-end smoke run (recipe: `design/Designer-Tessera/ledger/reports/smoke-2026-11-04.md`) on the merged result, as product.md says. Kong reviews each feature, as before. R-16 is withdrawn.
- Also: the init wedge (K-28, BUG #5374) is a sync bug fixed in its order `sync-init-wedge`; it holds no other feature's promote, and the Done-1 burn-down starts now against the integration tip, the wedge counting as mismatches like any other. Earlier text tying either to the wedge fix (#5374's "before the Done-1 burndown", #5321's wait on parity-cleanup) is withdrawn.
- Reason: the document already answered who runs the suite; the gap was that it was not being done, which is the orchestrator's job to correct, not a new ruling's. The burn-down is the measurement; holding it for a fix leaves no measurement.
- Not chosen: keeping R-16 (it contradicted product.md).

## R-18. The reference is codegraph-hub 1.6.2-sm.12 (fork commit 4fdda779) (Bob, 2026-11-04)
- Question: which fork commit do Tessera's answers match? Until now `f2b04c92` (`tests/parity/harness.conf` FORK_COMMIT, the settled entries' citations). Bob, 2026-11-04: "our version of codegraph-hub is now stable for you to use and for you to test against for verification of what you are building."
- Answer: the reference is codegraph-hub 1.6.2-sm.12, commit `4fdda779` of `team-codegraph/design/codegraph-ours` (release `team-codegraph/releases/colbymchenry-codegraph-1.6.2-sm.12`, the `codegraph` installed on this machine).
  1. Parity: FORK_COMMIT becomes `4fdda779` and the fork's goldens are regenerated at it before the first Done-1 burn-down count; the corpus pin (mootx01-ce `4e076e80`) stays.
  2. Lanes read the fork's source at `4fdda779` from now on. A settled entry citing `f2b04c92` stands unless the cited fork code changed in the range; then the code at `4fdda779` wins, and the gap is a parity difference to fix, not a question.
  3. The delta `f2b04c92..4fdda779` (54 commits, 178 source files) is listed by lane in `design/Designer-Tessera/ledger/reports/fork-delta-f2b04c92-4fdda779.md`. Each lane checks its files against the features it has done and orders the catch-up; the MISSION's "Left out" (installer, upgrade, telemetry, UI, hub-release) stays out. The new CLI commands `cycles` and `implementations` join the surface Tessera must match.
  4. The reference moves to a later hub release only by a ruling naming it, so the target never moves under a run.
- Reason: MISSION-tessera-2026-10-30.md:23 says Tessera matches "the current TypeScript fork", and the hub is now that fork, stable and installed; measuring against `f2b04c92` would count parity with a fork nobody runs.
- Not chosen: finish Done 1 against `f2b04c92` and catch up afterwards (parity with a superseded fork, then the work twice); follow the hub's tip as it moves (a moving target mid-run).

## R-19. Maintenance: a client waits at most for the one short step already running; the Kit release check reads the published repos' tags (2026-11-04)
- Question: (1) server spec 16 says a client call that needs the builder never waits on maintenance, but the builder runs one job to its end (`src/sync/builder/run_jobs.rs:15-18`); is "waits at most for one step" the reading? (2) Spec 17's last step needs a source for "a newer published Moot Kit release". Orc-Tessera #5505, from `workcrews/sync/ledger/reports/sync-maintenance-job-preflight-red.md` P2.
- Answer:
  1. Yes. Maintenance is queued as one job per step, and the TRUNCATE step as one job per index, all at the lowest class, so a client job never queues behind maintenance and waits at most for the one short step already running. Index work a step finds (a pinned worktree to bring current, spec 13) is queued as an ordinary sync job at its own class, not run inside maintenance.
  2. The release source is the published repos' tags. The build records, for each Kit dependency (moot-system: PersistenceKit, QueueKit; moot-memory: CorpusKit), the release it was built from (today v1.1.0) and the checkout path in `Cargo.toml`. The step runs `git ls-remote --tags` on each checkout's `origin` through `Git::run` (its 5 s bound), takes the `v<semver>` tags, and records any release newer than the built one. A failure (offline, timeout, no checkout) is a recorded failed step (spec 18). The step only records: nothing is fetched, rebuilt or shown in tool answers before parity.
- Reason: (1) the builder is single-job by design (spec 10); per-step jobs give the bound without a second writer beside the builder, and a TRUNCATE on one index is short. (2) A release is published when its tag is on the published repo; `ls-remote` sees it without changing the checkout, and the paths are already fixed in `Cargo.toml` (every worktree is on this machine).
- Not chosen: (1) a separate maintenance thread (a second writer path beside the builder for index work); one whole-window job (a client could wait for the window). (2) the local checkout's tags (they show only what someone fetched); `docs/MOOT-KIT-ISSUES.md`'s recorded version (a document, not a source of releases); fetching or pulling (changes a checkout other teams' builds read).
- Gap: SPEC-codegraph-server-2026-10-30.md item 16, "never waits on maintenance", should say "never queues behind maintenance; at most it waits for the one maintenance step already running". The text changes when Bob agrees.

## R-20. Builds run debug; the kernel's vendored grammars compile once, in their own crate (Bob, 2026-11-04, codeteam #5562)
- Question: when do builds and tests use `--release`, and how do new worktrees stop recompiling the kernel's five vendored C grammars?
- Answer:
  1. `--release` is for final performance testing only, and Bob says when that is. Every other build and test runs debug, through `make zone-test-one` and `make check`. Sessions get a quick release profile from codeteam (no LTO, 16 codegen units) so an accidental `--release` is not an hour; the shipping build keeps `Cargo.toml`'s settings.
  2. The kernel never changes, so its vendored grammars (kotlin, lua, scala, swift, dart), today compiled as C by the root `build.rs` in every new worktree, move into a small crate at the repo root, `kernel-grammars/`. Its `build.rs` compiles `../kernel/grammars/<name>/parser.c` and `scanner.c` with upstream's flags, and its lib exposes the `tree_sitter_<name>()` functions. `Cargo.toml` depends on it by the absolute path `/Users/bob/devlop/team-tessera/kernel/current/kernel-grammars`, a read-only checkout codeteam keeps (the kernel pin); after the feature lands on main, Orc-Tessera asks codeteam to repin it (`codeteam repin teams/tessera.toml kernel`). Nobody edits the pin checkout. Orc-Tessera's feature `kernel-grammars`.
- Reason: every worktree sees the same path, so cargo reuses the compiled grammars from its warm clone; debug builds keep the edit-test loop short.
- Not chosen: per-worktree grammar builds (the cost repeats in every worktree); routine release builds (slow, and they measure nothing until performance testing).
- Note: the kernel stays used unchanged (MISSION "What it's built from" 1); the new crate only compiles its files. A timing comparison such as the init time in `design/Designer-Tessera/ledger/reports/verify-hub-2026-11-04.md` is a debug-build observation, not a performance result.

## R-21. A test over 10 seconds run alone defends itself or moves to final verification (Bob, 2026-11-05)
- Question: the team standard (zone-tests skill, "Fast tests", Bob 2026-10-23: over 5 s alone is fixed or carries `// slow: <reason>`) was not enforced: 49 tests carry `// slow:`, while 387 distinct test names passed libtest's 60-second warning in the build queue's logs since 2026-11-04 (`design/Designer-Tessera/ledger/reports/slow-over-60s-2026-11-05.md`, which also holds other teams' names and load-inflated cases).
- Answer:
  1. Any test that takes more than 10 seconds run alone must defend why, or it is moved to final verification: `#[ignore = "final: <reason>"]`, run only in the final verification pass, never in a lane, review or gate run.
  2. The defence is a `// slow: <reason>` comment at the test plus an entry in the lane's list. Bob and the designer review the lists; only a defence they accept keeps the test in the normal runs.
  3. Each lane measures its tests run alone, lists every one over 10 s with its time and a defence or "move", and fixes what can be fixed (a real wait replaced by the event, a fixture cut to the point it proves, a fake in place of a real process, clock or network).
  4. From now on Kong fails a feature that adds a test over 10 s without an accepted defence. The 5 s fix-or-mark rule still stands under it.
- Reason: 90 % of a run is compile, and the remaining test time is dominated by a few long tests; a long test in every lane run costs every lead and every review, and most are long because of a real wait, not because the point needs it.
- Not chosen: raising the limit; keeping long tests in the normal runs on a comment alone (what let 387 pile up).

## R-22. Tessera becomes a Cargo workspace of crates drawn by command, with shared functions below (Bob, 2026-11-05; amended the same day)
- Question: Tessera was built as one crate (`product.md` "one Rust crate"; crate root ea2e7016, 2026-10-31), so any edit rebuilds the whole library test binary: 38.7 of about 69 job-hours in 24 h were compile (`design/Orc-Tessera/ledger/reports/time-analysis-2026-11-05.md` section 2). The house standard is a crate per owned unit (moot: one crate per Kit). How is it split? First answered "one crate per lane"; Bob, the same day: "think about this from the commands and then the shared functions between commands", and "R-22 was guidance".
- Answer:
  1. Tessera becomes a Cargo workspace of 33 library crates and the binary, drawn by command: code that one command reaches (a CLI command in `src/cli/run.rs:48-75`, an MCP tool in `src/tools/registry/tool_registry.rs:21-67`) is that command's crate; code several commands reach is a shared crate below them. The crates and the file-by-file map are in `design/Designer-Tessera/ledger/reports/workspace-plan.md` (v3) and `workspace-tools/crate-map.txt`, measured at integration 2a9951cd from CodeGraph's index: 0 cycles, no type split from its methods (`workspace-tools/check_crates.py`). The product still ships as one binary.
  2. Each lane owns the crates of its code (the plan's table): store `store`; extract `source-files`, `extract-base`, `extract-preparse`, `extract-erlang`, `extract`; resolve `strip-comments`, `resolve-base`, `resolve`; sync `repo-state`, `watcher`, `index`, `watch-sync`, `builder`, `builder-process`; tools `search`, `graph`, `tool-support`, `tool-explore`, `tool-grep`, `tool-node`, `tool-nav`, `tool-status`; server `host-lock`, `server-core`, `server-host`, `cli-support`, `cli-index`, `cli-nav`, `cli-host`, `cli-botlink`; Orc-Tessera `shared`, `kernel`, `kernel-grammars`, `cli` (the dispatcher and `tool_registry`, the one crate that names every tool) and the binary.
  3. The move is mechanical: `git mv` by the map (tests follow the file they test), the files the map re-homes (shared functions found in a command's folder, and dispatchers found in a shared base), a path rewrite generated from the map (`crate::<lane>::<module>::X` becomes `<crate>::<module>::X`; each crate keeps the old module tree under it), `test-support` features for test helpers used across crates, `pub` only where another crate uses an item (listed for Kong), `[workspace.dependencies]` with one `Cargo.lock`, and the `Makefile` with `DIR=` per crate. No logic changes; a move that needs one stops and is reported.
  4. Orc-Tessera does it as one feature, with the team stopped: no other lead runs; parked work is not carried across, and Orc re-issues the orders that still matter on the new layout afterwards. The proof is the one-to-one test-name map, `make check`, the whole suite once, and `make bin` with a `tessera init`, which the designer repeats from disk.
  5. `product.md`'s "one Rust crate" and its make table change to the workspace (harness text, Bob's to change; the text is in `design/Designer-Tessera/ledger/reports/product-md-r22.md`); the charter's "`lib.rs` is the crate's bridge" reads "each crate's".
- Reason: an edit rebuilds its crate and the crates above it, never the rest. The read side depends on neither extract nor resolve, so the indexing engine (about 50k lines) rebuilds no tool, and an explore edit rebuilds `tool-explore`, `cli` and the binary only; each crate's tests build alone.
- Not chosen: one crate per lane (the first answer: it keeps every tool and the indexing engine rebuilding together, and leaves shared functions in commands' folders); keeping one crate and tuning the harness alone; a partial split leaving sync, tools and server as one crate; splitting `resolve` and the tree-sitter core per language now (the name matcher branches into Rust and Swift inline, and language behaviour is methods on `ExtractorContext`: both need code changes, after parity).
- Amended (Bob, 2026-11-20, TS-WALLS, creator #15275): item 2's owners change, each crate going to the lane whose job it serves, option (a). codeteam's D587 had taken `shared`, `kernel`, `cli` and the binary crate from the orchestrator, and `vcs`, `fts-tokens`, `name-segments` and `crates/tessera/tests/validation` had no owner (`design/Designer-Tessera/ledger/reports/walls-unowned-crates.md`). Now:
  - server: `cli`, the binary crate (`crates/tessera/src` and its `Cargo.toml`), and the validation harness's `main.rs` and `install_check.rs`;
  - store: `shared`, `fts-tokens`, `name-segments`, and `validation/store_perf.rs` (Orc-Tessera may move it to a lane that fits better);
  - sync: `vcs`;
  - extract: `crates/kernel`, the `kernel/` subtree and `kernel-grammars`;
  - each lane: its own `crates/tessera/tests/validation/<lane>/`.
  The manifest (`teams/tessera.toml`, codeteam 51e5cbe) is the record. Not chosen: (b), the server lane taking all of validation.

## R-23. A test never fails for load: one that cannot pass on a busy machine is in the wrong group and is moved (Bob, 2026-11-09, codeteam #6573)
- Question: what is done with a test that fails, times out or runs slowly because the machine is busy? Until now it bounced the landing and went back to the coder: S-34 (a test passes on this machine as it is; fix the fixture), S-57, S-84 and R-21's defence list.
- Answer:
  1. Bob: "There is no such thing as a test that fails for load." "I never asked or implied that a test that failed because of load would bounce back to the coding for a fix."
  2. Such a test waits on a clock, a real process or a real file event, so it is an integration or validation test in the unit run. It is moved to the integration or validation group as a small patch when it is seen, riding with the work that found it (codeteam's brief `team-codeteam/briefs/brief-three-kinds-of-test-2026-11-09.md`: the three kinds, the group parameter, where each group runs).
  3. Stopped: bouncing or holding a work order for it, opening fix work for a coder, re-running to see whether it passes, and reporting it to Bob as a failure.
  4. This overrules any ruling or settled entry that says a test slow or failing under load must be fixed before the work is done. S-34's order to rework a fixture so a real-process test passes under load, S-57's proof-of-load route for a push, and S-84's and S-50's load allowances are no longer how such a test is handled: it moves. R-21's `// slow:` defence and its `final:` ignore are replaced by the groups once the group parameter is in (brief section 6).
  5. First moves, named by codeteam from the day's eight bounces: `builder::rearm_watch_tests`, `watch_sync_live` (`crates/tessera/tests/sync`), `tessera_side::stop_tests`, and `cleanup::inspection_tests::snapshot_diagnostics_tests`.
- Reason: a unit test is deterministic and does not depend on timing, sleeps or machine load (the brief, section 1); a busy machine is never a reason for anything.
- Not chosen: fixing each fixture until it passes under load (what S-34 began, and what bounced eight landings on 2026-11-09); a quiet window for the unit run.

## R-24. Tessera reads history: sparse and per-zone indexes, a request answered over its zone, one VCS-neutral seam, and parity measured on the larger set (Bob, 2026-11-11, #6775 and the design chat)
- Question: Bob's mission addition `~/dev_docs/forge-design/7-TO-TESSERA-reading-history.md` gives Tessera the reading half of version control for branch flow v5.5 and Forge. It names five things: the functions changed between two commits, who those changes reach, the tests for changed files, the index layout v5.5 needs, and an index that knows its commit. Item 4 contradicts server spec rules 3, 7 and 11, which parity is measured against. Where does each item fall, and what does the layout become?
- Answer:
  1. **Tessera reads version control and never writes it.** No commit, no ref move, no checkout and no index write in a user's repository. The writing half is a separate program, and policy belongs to codeteam (later Forge).
  2. **Sparse indexes (amends spec rule 3).** An index may cover only the paths a sparse folder holds; Bob wants this so Jujutsu can run on top of git. There is one full index on integration and one per zone. "None per request" is met because a request holds no copied or full index: it has only an overlay holding the rows of the paths it has changed (item 3), read over its zone's index.
  3. **A request is answered over its zone (amends spec rule 7).** A query from a request folder is answered from the request's *overlay* for the files it holds. Neither the overlay nor the request folder's registration exists yet; they are built as R-24's layered step (design D1/D2, the sync lane). The overlay will be a small store held with the request folder's registration, not a copy of any index; the existing sync will build it, writing only to the overlay and reading through the zone below. It will hold the rows of the files the request holds, which are the files it has changed or is about to change. Every other file is answered from the zone's index, and the two answers are merged into one that covers the whole repo, so a request working on a few files never hydrates the whole repo. Wherever the request holds a file, its rows win and the zone's rows for that file are hidden. A zone edge that points into a hidden row (a function moved from file A to file B, or renamed, or deleted) is resolved again by its name against the merged view. That edge either finds the function's new home or is reported as unresolved, which is the truth about the code at that moment. Matching symbols that move between files is the resolver's job, not git's, because git detects renames only for whole files. Bob: a complex piece of code is acceptable here; it is a very powerful feature.
  4. **A landing folds into the index (replaces spec rule 11's copy-in).** When a request lands, its rows replace the zone's rows for those files, and edges into the replaced rows are resolved again. The zone's index is folded into integration's full index the same way. Nothing is rebuilt from scratch, and the per-file content hashes the index already keeps show which files differ.
  5. **One VCS-neutral seam.** Every version-control read in the shipped code goes through one trait that names no git concept. It answers four questions: which revision a folder is at, which paths changed between two revisions (added, changed or deleted), which files are tracked, and where the working copy's root is. Git is one implementation of it, and another (Jujutsu, say) can be added without touching the code that calls it. Today's `repo_state::Git` runs `git <args>`, and `shared::git::git_output` and `source-files` start git directly; all three move behind the trait. Test helpers that build real repositories are exempt. Nothing beyond git is planned; Bob's reason is that a seam is cheaper to put in now than to retrofit.
  6. **Order and measure.** Each item is built at the point where building it avoids rework (Bob, 2026-11-11), which may be before Done. Done itself is unchanged (item 7): Done 1-3 compare Tessera with the fork. Bob's words, "You can still measure 'parity' with the new superset of feature and measure the new stuff seperately", mean the progress report shows two counts: the fork comparison, and R-24's pieces. The fork already has `blast`, `orphans`, `affected` (tests for changed files) and `--fresh`, which cover most of items 1, 2, 3 and 5. The new parts are the signature/body split with the kit on each row, a query over any two commits, and refusing to answer (or saying so) when the index is not at the commit asked for. The changes to spec rules 3, 7 and 11 and the seam come first, because they set the target for R-24's new pieces and the layered code is built to them; Done 1-3 is still measured against the fork (item 7).
  7. **Scope against Done and R-11 (from 2026-11-11).** MISSION Done 1-3 are unchanged: they compare Tessera with the fork, and nothing in R-24 changes that comparison. R-24's new pieces are counted separately and do not gate Done. R-11 is amended in one point only: the spec changes this ruling names (rules 3, 7 and 11, and a new rule for the seam) are made now, on Bob's go, not held for the after-parity list. Every other part of R-11 stands. The spec text is written in a separate designer work order, which lands before the layered code that depends on it.
- Reason: v5.5 G1 and G7 and Forge's `tessera-client` need these answers from the tool agents already call. Building rule 11's copy-in and then tearing it out, or building direct git calls and then putting a seam over them, are both rewrites.
- Not chosen: deferring the whole addition until after parity (item 4 would mean rework); an index copied into every request folder (rule 11 as written); finding moved symbols through git's rename detection; leaving git as the only possible VCS.

## R-25. Four kinds of test: a zone unit test proves the file a change touches, a zone integration test checks the change with the rest of its zone, a repo integration test checks the interface between two zones, and validation is the full drive; each runs on its own (Bob, 2026-11-14, creator #10207 and #10221)
- Question: rule 11 (Bob, 2026-11-14) says a test a change adds or moves must be in its right group before the change lands, and the reviewers check every one. The reviewers first got creator's paraphrase of the groups (08:39): a unit test "calls one of our functions and nothing else of ours, and touches no file, process, git, database, network or clock". Reviews under that wording disagreed the same morning: whether a store test on a temporary SQLite file is a unit test (settled S-88), and whether a clock read through a shared helper counts. What decides a test's kind, and how do the kinds relate?
- Answer:
  1. Bob, in his words: "ZUT and ZIT are confined to a zone/lane; ZUT test the files you change. ZIT are the interaction with other parts of that zone. When you build you use ZUT to prove your file changes are done; ZIT check the interaction of your changes with the zone; ZIT uncover blind spots and gaps in the blast radius." (#10207)
  2. Bob's follow-up (#10221): there are four kinds of test, not three. The reviewers apply them as follows (creator #10207 and #10221; agent catalog efe1d05):
     - **ZUT, zone unit test:** it tests the file you change, that is, that file's one public symbol and its private helpers. Anything in another file is faked, or is simple enough to use directly. Rule 11's lines still hold: no network, no real database or live service, and no timing.
     - **ZIT, zone integration test:** it tests your change with the other parts of the same zone, calling them for real, inside that zone only.
     - **RIT, repo integration test:** it tests the interface between two zones, kit by kit. Nagatha writes them. Bob: "A ZIT and a RIT are not the same thing."
     - **Validation:** the full drive after landing, as before.
  3. Each kind runs on its own. Bob: "A RIT should not have to run ZIT, and ZIT should not have to run ZUTs." The level below has already proved itself before the work reaches the next one.
  4. Folders stay as they are. A test's name says which kind it is.
  5. This replaces the 08:39 wording from each reviewer's next review; rule 11 and Kong's check 4 now say it. A test that landed under the old wording and is now in the wrong kind is moved when it is seen, and blocks nothing.
  6. R-23 stands: a test that cannot pass on a busy machine is in the wrong group, and it is moved.
- Reason: a change's zone unit tests prove that its own files are done. Its zone integration tests check how it works with the rest of the zone, which is where blind spots and gaps in the blast radius show up. Repo integration tests check the seams between zones. Because each level has proved itself before the work reaches the next, no kind reruns the one below it. Creator's paraphrase caused the morning's disagreements (#10207).
- Not chosen: the 08:39 wording quoted in the question; three kinds, with a zone's own integration tests and the tests between zones as one kind (Bob: "A ZIT and a RIT are not the same thing").

## R-26. The designer decides what Done is and drives the team to it; when it is met, Bob tests (Bob, 2026-11-14, in chat)
- Question: Bob asked whether any questions were open, and was offered the after-parity list. What does he want brought to him, and when?
- Answer: Bob, in his words: "nope I just want you to decide what done looks like and drive towards completion so we can test what you have created".
  1. The designer defines Done and drives to it. The definition is S-148 (team/settled.md): seven checks on one counted run as shipped. Its detail is in design/Designer-Tessera/ledger/reports/done-2026-11-14.md.
  2. When Done is met, Bob tests what the team has built. That changes R-11 in one point: the first thing that goes to Bob is Tessera to test, at Done as S-148 defines it. The rest of R-11 stands, and the after-parity list waits for that point.
  3. Replacement is unchanged: MISSION :50 replaces the fork when all three of its measures pass. Bob's test is S-148's addition before that point, and the MISSION wording for it is on the after-parity list (S-148, Gap).
- Reason: Bob's judgment is worth most once there is a working program to judge (R-11's own reason). He wants that program to test, and not more questions on the way to it.
- Not chosen: bringing the after-parity list to Bob now (he declined it).

## R-27. Tessera's command is `ts` (Bob, 2026-11-16, NOTE #12045 from his chat session; recorded under "Names" in ~/dev_docs/forge-design/12-OBJECTIVE-tatertot.md)
- Question: what command does Tessera's binary answer to? S-6 had settled on `tessera`.
- Answer: Bob, in his words: "follow unix the commands: ts, tm, mr". Tessera's command is `ts`, Temperare's is `tm` and Mortar's is `mr`. The product keeps its name, and the MCP tool names (`codegraph_*`) do not change. Bob left two calls to the designer: whether `tessera` also stays as a second command, and when the change is made, measured against Done. Both are settled in S-171 (team/settled.md). At install, moreutils' own `ts` command can clash; it is not on Bob's Mac.
- Reason: the team's tools follow Unix's two-letter commands.
- Not chosen: `tessera` as the only command (S-6's first clause, which this replaces).

## R-28. Temperare's slop report is a superset of Tessera's: Tessera's measures are a crate another tool can link, and the merged receipt is Temperare's (Bob, 2026-11-16, creator #12072)
- Question: Temperare (`tm`, the checking tool, team-temperare) now exists. Who owns the slop receipt of R-9 and SPEC-slop-receipt-2026-11-02.md, and what does Tessera build for it?
- Answer: Bob, in his words: "Temperare slop report should be a superset of Tessera's; it can call Tessera to do part of its report for it, and then add other checks on top of it, but both tools do need to run independently. Temperare could, if Tessera's slop code is small enough, include it as a library, and then run it directly if Tessera isn't installed and call Tessera if it is." For Tessera, as creator relayed it:
  1. The slop measures are one crate of their own: CC, cognitive complexity, SLOC, mass, erosion, verbosity, clone lines and trivial wrapper. The crate reads source files and needs no index, server or Tessera state, so another tool can link it. It is kept small, which is Bob's reason for linking it.
  2. `ts slop <path> [--base]` runs that crate and adds what needs the graph: single-use callables and orphans.
  3. `make slop-check` stops merging ast-grep, clippy and SwiftLint output: the merged receipt is Temperare's. The spec is amended to say so (SPEC-slop-receipt-2026-11-02.md, this landing).
  R-9 stands: the slop work is built last, and nothing moves up the queue.
- Reason: both tools must run on their own. Temperare builds on Tessera's measures instead of repeating them, and a small crate lets it do so without Tessera installed.
- Not chosen: Tessera merging the linters' output into the receipt (the spec before this ruling); Temperare building its own copy of the measures.

## R-29. PersistenceKit and QueueKit are pinned to Moot's EE code until Moot publishes (Bob, 2026-11-17, creator #12755)
- Question: the cold index must beat the fork's (S-175). That needs PersistenceKit's bulk-write bracket (`Storage::with_bulk_writes`, be51c171c1) and a page cache and temp store setting. They exist only on mootx01-ee's develop/1.1.x, and no published release has a date. R-3 names the published repos and lists a pin of mootx01-ee under Not chosen. Wait for the release, or pin EE?
- Answer: Bob, in his words: "Tessera doesn't need the release; it can pin from what is there now. There's no reason to wait for official." As creator relayed it:
  1. persistence-kit and queuekit, and corpus-kit's persistence-kit patch, with SQLite matched, become a git dependency on codedaptive/mootx01-ee at one pinned develop/1.1.x rev that carries be51c171c1 (457c54020b on 11-17). The rev is pinned, and the branch is not followed.
  2. This overrides R-3 for PersistenceKit and QueueKit until Moot publishes a release that carries what Tessera uses. Then they return to the published repos (R-6's recheck).
  3. If the page cache and temp_store=MEMORY setting is not on EE yet, Tessera sets it through PersistenceKit's pragma surface, or asks Orc-Moot for that one change on develop and pins again when it lands. R-13 still holds: no side doors beside the Kit.
  4. S-166's two cold-index fixes, no auto-checkpoint during a cold build and the page cache, are un-parked now.
- Reason: speed is a Done gate (S-175), and the code it needs exists today. Waiting for a release with no date holds Done for nothing.
- Not chosen: waiting for v1.1.5 (S-166 (a), now superseded); following the develop branch instead of pinning one rev.
- How it applies (S-181): corpus-kit itself and the convergence-kit patch move to the same rev. All four share PersistenceKit's types, and published CorpusKit v1.1.0 calls the RowStore transaction methods EE dropped, so a mixed set does not build. The speed gate R-29 serves is item 4 of MISSION's Done list.

## R-30. Each tool installs itself the same way, modelled on mootx01 install (Bob, 2026-11-18, creator #13724)
- Question: MISSION left the installer out. How do Tessera, Mortar and Temperare install?
- Answer: Bob, as creator relayed it: "each tool installs itself the same way, modelled on mootx01 install. Same contract in tessera (ts), mortar (mr) and temperare (tm); each repo writes its own code in its cli lane."
  1. `<tool> install` places the binary in `~/.local/bin`, with no root (XDG). Config goes to `~/.config/<tool>`, state and caches to `~/.local/state/<tool>`. If the binary is running from a package manager prefix (`/opt/homebrew`, `/usr/local`), it skips placement, as `mootx01 --no-place` does; `--no-place` forces that. The long name is the real file.
  2. The short name is a symlink to it, never a hard link, so an upgrade carries the link with it. Before linking, install checks PATH: if another program already owns the short name (moreutils `ts`, myrepos `mr`), it skips the link and says so; `--short-name` forces it.
  3. Harness wiring is offered, never required; the bare binary works alone. `--target` is a comma list of detected harnesses (claude, codex, cursor), with an interactive picker by default. `--mode skill` writes the tool's skill file (Claude Code: `~/.claude/skills/<tool>/SKILL.md`; `--location local` writes the project's `.claude/skills`). Tessera also offers `--mode mcp` and `--mode both`, wiring its MCP server as mootx01 does. The skill text ships inside the binary, so it matches the installed version. `-y` installs everything detected without prompts.
  4. `<tool> uninstall` removes exactly what install placed (binary, links, skill files, MCP entries) and nothing else.
  5. `--version` prints the version and the commit.
  Tests: install and uninstall into a temporary HOME, symlink and clash handling, harness detection on fake config dirs, skip-placement under a fake package-manager prefix. Bob asked for a report when it has landed and `<tool> install -y` works on his Mac.
- Reason: one way to install every team tool, with no root, and harness wiring as a choice.
- Not chosen: no installer (MISSION "Left out" before this ruling); the fork's installer.
- How it applies: `SPEC-install-2026-11-18.md`. The designer's readings for Tessera (the MCP entry's name, foreign entries, the state directory default, `-y`'s mode, hooks, Done) are S-193.

## R-31. Going public: Tessera stays private until the Kits ship as an SDK (Bob, 2026-11-18)
- Question: what must change before Tessera's repo goes public (TS-PUB-DEPS, -NAMES, -HISTORY, -DOCS, -LICENSE)?
- Answer: Bob:
  1. Dependencies: "You have to wait until we update those kits as sdk; for now you are a private repo that pulls from local." The Moot Kit dependencies (R-29, which overrides R-3) and the release check's local paths (R-19) stay until the Kits are published as an SDK.
  2. Names in code: comments stay as they are ("nobody cares").
  3. History: the public repo starts from one squashed root commit.
  4. Docs: `docs/` ships as it is ("nobody cares").
  5. License: MIT, as upstream CodeGraph; the security contact is security@codedaptive.com.
- Reason: going public waits on the Kits; nothing else needs scrubbing.
- Not chosen: git-tag Kit dependencies now; scrubbing names or citations; public editions of the docs; publishing the build-log history; Apache-2.0.
- How it applies: LICENSE gets the MIT text over the third-party notices, and the README's license line says MIT. Nothing else is ordered until the Kits ship as an SDK.
- Amended by R-32 (2026-11-19): (3) is replaced; the public repo carries the full history.

## R-32. Publishing: as it is, history included; the Backporter owns a clean `main` (Bob, 2026-11-19)
- Question: the 11-19 Backporter scrubs private names and citations from each public release, while R-31 (2)/(4) keep them (S-208, Orc #14615). Which governs, and what does the public repo carry?
- Answer: Bob:
  1. Tessera publishes as it is, history included. Names, citations and paths are not scrubbed; the Backporter no longer keeps anything private.
  2. Our `main` becomes `develop`: the top of the sandbox, messy, with its full history. The Backporter devises a periodic cleanup of it but never cleans its history. Anyone tracking `develop` who loses the connection after a squash or reset deals with that themselves. Something that leaks into `develop` gets a GitHub delete request.
  3. The Backporter creates a new, clean `main`, the stable origin. It tidies only what goes onto `main`, and does any prep for `main` in the branch `candidate`.
  4. The Backporter makes the repo public and owns its security settings and GitHub repo adjustments at large.
  5. R-31 (1) stands: nothing publishes until the Kits ship as an SDK.
- Reason: "nobody cares" about names in the sandbox; `main` is the stable line, `develop` is where we get messy.
- Not chosen: scrubbing names or citations (the Backporter's step 4); one squashed public root (R-31 (3)); cleaning `develop`'s history.
- How it applies: Orc-Tessera sends this to Orc-Codeteam for the Backporter's orders and the branch rename; S-208 is closed.
- Amended by Bob's premise for every tool repo (Bob, 2026-11-19, creator #14684), by these branch names:
  - `main`: clean and public facing, polite and well behaved.
  - `candidate`: where the next `main` is prepared.
  - `develop`: "a hive of scum and villainy". Nobody but us bases work on it. We cut our work trees from it and break things; we may leave a mess, squash or delete history, and anyone outside who forks it does so at their own peril.
  - The Backporter runs `develop` to `candidate` to `main`. It fixes and cleans things in `develop` as they appear, and does not worry about `develop`'s history.
  - A hard boundary, if one is ever needed, adapts the "-ce" pattern used for codeteam-ce (a separate scrubbed repo). Until then, no scrubbing.
  - Where this amendment differs from the answer above, the amendment holds: it replaces item 2's periodic cleanup (the Backporter cleans `develop` as things appear) and item 3's scope (the Backporter also fixes things in `develop`), and it supersedes "cleaning `develop`'s history" under Not chosen (we may squash or delete `develop`'s history).

## R-33. Every answer that replaces reading opens with a tokens-saved estimate, as graft's did (Bob, 2026-11-20, creator #15056)
- Question: should Tessera show the agent, and through it the user, what each answer saved against reading the files it covers?
- Answer: Bob: "add a tokens-saved estimate to your tool, as graft had it". It is in the agent's context so users see why they want the tool.
  1. The line: the first line of every answer that replaces reading, in this form: `[<tool>] tokens saved ≈ N (P%) — this output ≈ X tok vs <baseline> ≈ B tok (estimate)`. Tokens are characters divided by 4.
  2. The ask: the line ends with graft's ask: at the end of its reply, the agent tells the user the total saved this turn, summed across that tool's calls.
  3. JSON output carries the same numbers in a `saved` object: what was counted and its character total.
  4. An off switch in the tool's user configuration, documented in its help, turns the line and the ask off; the JSON field stays.
  5. Each answer appends one line to `~/.local/state/<tool>/savings.jsonl`: time, folder, verb, output tokens and baseline tokens, so the deck can total it per team and day.
  6. The help text says the number is an upper bound against reading everything whole.
  7. The baseline, for Tessera: every search, callers, node and explore answer, against reading whole each file the answer covers (exactly graft's).
  8. It is a milestone after Done, not part of Done.
- Reason: the saving is the reason to use the tool; the line puts it where the user sees it.
- Reference: graft 0.16's outputs at `/Volumes/llm_models/archive/replay-bench/cases/gs002/wt/fleet/golden/graft-0.16/grep/*.txt` (the line and the ask) and `*.json` (`"saved": {"files": 81, "baselineChars": 2161007}`).
- How it applies: Orc-Tessera cuts the work order once Done is met. `<tool>`'s folders follow R-30 (`~/.config/tessera`, `~/.local/state/tessera`, `$XDG_*` when set).

## R-34. D5 is judged on the machine as it is; there is no quiet-window run (Bob, 2026-11-21, creator #15946)
- Question: the machine runs at a load of 50 to 170, and the fork's wall time moves with it far more than Tessera's (83.3 s in parity-cold-index-timing-4, 150.4 s in timing-4b, at loads of 56 to 80 and with the same CPU time). Does D5's timed run wait for a quiet machine?
- Answer: Bob: "there is no timed run on a quiet machine. It isn't needed and it is ceremony. Nothing waits for a quiet window, now or later." D5 is judged from the counted runs: Tessera and the fork back to back on the machine as it is, with the load written beside each number. The speed fixes go on as ordered, and counted-4 runs whenever they land.
- Reason: Bob's: a quiet run "isn't needed and it is ceremony"; the counted runs already time both tools back to back.
- How it applies: the bar is the fork's wall time in the same counted run, at whatever load that run sees. Load, CPU (user and sys) and peak memory are written beside each wall time. No load threshold gates a run. Entered 2026-11-22: it was missed on 11-21, and a load threshold was ordered and withdrawn because of it (Orc-Tessera #16488, #16491).

## R-35. Sessions reach the one server over MCP streamable HTTP; the stdio relay is the fallback (Bob, 2026-11-23, creator #16842)
- Question: every session today runs a stdio relay to the one server. On Bob's Mac, 102 sessions run CodeGraph's relay, two node processes each: about 205 processes and 3.9 GB of RAM just passing messages. Tessera's README describes the same relay design. How do sessions reach Tessera's server?
- Answer: Bob, restating an order he gave for CodeGraph's hub and for Tessera that never reached a spec: "sessions talk to the one server over HTTP, and the stdio 'serve --mcp' relay is only the fallback." As creator relayed it:
  1. The one server also serves MCP over streamable HTTP on 127.0.0.1, on a fixed port recorded in its state folder, local only.
  2. A session's MCP entry is `{"type": "http", "url": "http://127.0.0.1:<port>/mcp", "headers": {...}}`. The per-session settings the relay takes today (repository anchor, zone focus, tool list) travel as headers, filled from the session's environment (Claude Code expands `${VAR}` in url and headers).
  3. `tessera serve --mcp` stays as the fallback, for clients without HTTP (Claude Desktop) and for when the server is down. It is one process, never a launcher plus a child.
  4. The README and `tessera install` describe HTTP first.
- Reason: one process per session, kept only to pass messages, costs the machine more than the server itself.
- Not chosen: the stdio relay as the primary path (the README's design before this ruling); a relay of a launcher plus a child.
- How it applies: `SPEC-codegraph-server-2026-10-30.md` items 20-22 and `SPEC-install-2026-11-18.md` item 9. The designer's readings (the port record, the header names, sessions, how the server is started, the Origin check, which harness gets which entry) are S-648 (team/settled.md). It is milestone 9 of the plan (MOOT `milestone tessera 9`): after milestone 8, and before codeteam-jj moves teams beyond the first two to `ts`.
