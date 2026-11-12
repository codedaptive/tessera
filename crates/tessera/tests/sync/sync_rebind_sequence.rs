//! Sync rebind, continued (`sync_rebind.rs` has the single-step cases): the per-name ceiling on a hub name, a
//! definition added across a sequence of syncs, and a removed duplicate re-opening a parked reference. Fork
//! 4fdda779, `__tests__/sync-rebuild-convergence.test.ts` and extraction/index.ts; they land with sync-rebind-reopen.

use crate::sync_rebind_support::indexed;

// Hub file (convergence:414): 501 callers of `push` exceed the 500-per-name ceiling, so the sync declines to rebind
// `push` and every edge stays on its old target; `tug`, under the ceiling in the same sync, rebinds. Knowingly not
// a cold build's answer for `push`.
#[test]
fn a_name_over_the_ceiling_is_declined_while_a_rare_name_rebinds() {
    const OVER_CEILING: usize = 501;
    let hot: String =
        (0..OVER_CEILING).map(|i| format!("export function hot{i}(): number {{\n  return push({i});\n}}\n")).collect();
    let defs = "export function push(n: number): number {\n  return n;\n}\nexport function tug(n: number): number {\n  return n;\n}\n";
    let fixture = indexed("rebind-hub", &[
        ("src/hot.ts", &hot),
        ("src/rare.ts", "export function rare(): number {\n  return tug(1);\n}\n"),
        ("src/zzz_defs.ts", defs),
    ]);
    assert_eq!(fixture.call_targets("push"), vec!["src/zzz_defs.ts"; OVER_CEILING]);
    assert_eq!(fixture.call_targets("tug"), ["src/zzz_defs.ts"]);
    fixture.write("src/aaa.ts", &defs.replace("return n;", "return n * 2;"));
    fixture.sync();
    assert_eq!(fixture.call_targets("push"), vec!["src/zzz_defs.ts"; OVER_CEILING], "push is declined, not rebound");
    assert_eq!(fixture.call_targets("tug"), ["src/aaa.ts"], "the control rebinds");
}

// Added definition changing a lower binding (convergence:144 within the full :297 sequence): adds, a body-only
// edit, a move, a definition for a reference that never resolved, a delete of the winner, and a new winner last,
// so the final state is one only re-resolution reaches.
#[test]
fn a_sequence_of_adds_edits_moves_and_deletes_stays_converged() {
    let defn = |name: &str, body: &str| format!("export function {name}(n: number): number {{\n  return {body};\n}}\n");
    let caller = "export function run(): number {\n  return pct(1) + fmt(2) + collect(3);\n}\n";
    let fixture = indexed("rebind-sequence", &[
        ("src/caller.ts", caller),
        ("src/util/zeta.ts", &defn("pct", "n")),
        ("src/util/omega.ts", &defn("fmt", "n")),
    ]);
    fixture.write("src/util/alpha.ts", &defn("pct", "n * 2"));
    fixture.sync();
    assert_eq!(fixture.call_targets("pct"), ["src/util/alpha.ts"], "step 1: the added first definition wins");
    fixture.write("src/util/alpha.ts", &defn("pct", "n * 3"));
    fixture.sync();
    fixture.write("src/util/omega.ts", &defn("other", "n"));
    fixture.write("src/util/beta.ts", &defn("fmt", "n"));
    fixture.sync();
    fixture.write("src/util/gamma.ts", &defn("collect", "n"));
    fixture.sync();
    fixture.remove("src/util/alpha.ts");
    fixture.sync();
    fixture.write("src/util/aaa.ts", &defn("pct", "n * 5"));
    fixture.sync();
    assert_eq!(fixture.call_targets("pct"), ["src/util/aaa.ts"]);
    assert_eq!(fixture.call_targets("fmt"), ["src/util/beta.ts"]);
    assert_eq!(fixture.call_targets("collect"), ["src/util/gamma.ts"]);
    fixture.assert_converged();
}

// Removed duplicate re-opening a parked reference (fork 4fdda779: after the rebind, src/index.ts:1641-1650 reopens the
// failed refs under the changed names, reopenFailedReferences(getRetryableFailedReferences(definitionDelta)), at
// src/db/queries.ts:5294 and 5011; the fork has no test). Tessera parks a
// call whose name has more than 500 definitions (`AMBIGUOUS_NAME_CEILING`, resolve/src/name_match/
// match_by_exact_name.rs:122). With 501 `pct`s the unchanged caller is parked; deleting alpha.ts leaves 500, which a
// cold build binds into zzz_defs.ts, so only a reopen of the parked call reaches it.
#[test]
fn a_removed_duplicate_reopens_a_parked_call() {
    const AT_CEILING: usize = 500;
    let pct = "export function pct(n: number): number {\n  return n;\n}\n";
    let fixture = indexed("rebind-parked", &[
        ("src/caller.ts", "export function run(): number {\n  return pct(1);\n}\n"),
        ("src/alpha.ts", pct),
        ("src/zzz_defs.ts", &pct.repeat(AT_CEILING)),
    ]);
    assert!(fixture.call_targets("pct").is_empty(), "501 candidates: the call is parked, not bound");
    fixture.remove("src/alpha.ts");
    fixture.sync();
    assert_eq!(fixture.call_targets("pct"), ["src/zzz_defs.ts"], "500 candidates: the reopened call binds");
    fixture.assert_converged();
}

// Pass 1 over the changed files only (S-91; fork 4fdda779 resolves the changed files' references before the
// watermark, src/extraction/index.ts:4019 and 4025, and sweeps the rest after the rebind, src/index.ts:1733-1777).
// hot.ts holds exactly 500 unimported `push` calls, at the ceiling; pinned.ts's one call binds through its import to
// zzz_mod.ts. The sync edits zzz_mod.ts, which sends pinned.ts's references back to pending, and adds aaa.ts, a new
// first `push`. Resolving pinned.ts in pass 1 counts 501 `push` edges at the watermark, over the ceiling, and the
// rebind declines; the fork counts 500 and rebinds hot.ts to aaa.ts, as a cold build does.
#[test]
fn an_unchanged_files_pending_references_do_not_count_against_the_ceiling() {
    const AT_CEILING: usize = 500;
    let hot: String =
        (0..AT_CEILING).map(|i| format!("export function hot{i}(): number {{\n  return push({i});\n}}\n")).collect();
    let push = |body: &str| format!("export function push(n: number): number {{\n  return {body};\n}}\n");
    let pinned = "import { push } from './zzz_mod';\nexport function p(): number {\n  return push(0);\n}\n";
    let fixture = indexed("rebind-pass1-ceiling", &[
        ("src/ppp.ts", &push("n")),
        ("src/zzz_mod.ts", &push("n")),
        ("src/hot.ts", &hot),
        ("src/pinned.ts", pinned),
    ]);
    let tally = |files: Vec<String>| {
        let mut counts = std::collections::BTreeMap::new();
        files.into_iter().for_each(|file| *counts.entry(file).or_insert(0usize) += 1);
        counts.into_iter().collect::<Vec<_>>()
    };
    let built = vec![("src/ppp.ts".to_string(), AT_CEILING), ("src/zzz_mod.ts".to_string(), 1)];
    assert_eq!(tally(fixture.call_targets("push")), built, "500 unimported calls bind to ppp.ts; pinned.ts's import binds one more");
    let counted = fixture.store.resolution_edges_by_target_name(&["push"], usize::MAX, None).unwrap().len();
    assert!(counted > AT_CEILING, "pinned.ts adds a counted edge: {counted} edges into `push`");
    assert!(fixture.store.resolution_edges_by_target_name(&["push"], AT_CEILING, None).unwrap().is_empty(), "so the ceiling declines it");
    fixture.write("src/zzz_mod.ts", &push("n + 0"));
    fixture.write("src/aaa.ts", &push("n * 2"));
    let rebound = vec![("src/aaa.ts".to_string(), AT_CEILING), ("src/zzz_mod.ts".to_string(), 1)];
    assert_eq!(tally(fixture.rebuilt_call_targets("cold", "push")), rebound, "a cold build of the final tree");
    fixture.sync();
    assert_eq!(tally(fixture.call_targets("push")), rebound, "hot.ts rebinds to aaa.ts; pinned.ts stays on its import");
    fixture.assert_converged();
}
