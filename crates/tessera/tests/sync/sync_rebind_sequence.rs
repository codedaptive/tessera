//! Sync rebind, continued (`sync_rebind.rs` has the single-step cases): the per-name ceiling on a hub name, a
//! definition added across a sequence of syncs, and a removed duplicate re-opening a parked reference. Fork
//! 4fdda779, `__tests__/sync-rebuild-convergence.test.ts` and extraction/index.ts; red until sync-rebind-reopen,
//! `#[ignore]`d like the rest.

use crate::sync_rebind_support::indexed;

// Hub file (convergence:414): 501 callers of `push` exceed the 500-per-name ceiling, so the sync declines to rebind
// `push` and every edge stays on its old target; `tug`, under the ceiling in the same sync, rebinds. Knowingly not
// a cold build's answer for `push`.
#[test]
#[ignore = "red until sync-rebind-reopen"]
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
#[ignore = "red until sync-rebind-reopen"]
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

// Removed duplicate re-opening a parked reference (fork extraction/index.ts:1641-1650, queries.ts:5011 and 5294;
// the fork has no test). `x.go()` has two candidate `go` methods; once b.ts goes, one remains. Seen 2026-11-11 at
// 4d98e14c: Tessera binds `x.go()` (receiver `any`) neither before nor after, and a cold build of the final tree does
// not bind it either, so this shape shows no reopen; it guards convergence only. A shape Tessera parks and then binds
// is for the sync-rebind-reopen lead to name at tests-first.
#[test]
#[ignore = "red until sync-rebind-reopen"]
fn a_removed_duplicate_reopens_a_parked_member_call() {
    let fixture = indexed("rebind-parked", &[
        ("src/caller.ts", "export function run(x: any): void {\n  x.go();\n}\n"),
        ("src/a.ts", "export class A {\n  go(): void {}\n}\n"),
        ("src/b.ts", "export class B {\n  go(): void {}\n}\n"),
    ]);
    assert!(fixture.call_targets("go").is_empty(), "two candidates: `x.go()` is not bound");
    fixture.remove("src/b.ts");
    fixture.sync();
    fixture.assert_converged();
}
