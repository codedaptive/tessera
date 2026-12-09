use crate::done::overlay::judge_answers;

const OK: &str = "[]\n--- exit 0 ---\n";
const OPENER: &str = "crates/tool-support/src/project/open_indexed_project.rs:13";
const MERGED_VIEW: &str = "crates/tool-support/src/project/indexed_project_open_overlay.rs:30";

/// The nine queries done-6.sh asks, each answered `[]` with exit 0 on both sides, except the `changed` rows (name,
/// worktree, fresh); a name of `dropped` has no row.
fn answers(changed: &[(&str, &str, &str)], dropped: &[&str]) -> Vec<(String, String, String)> {
    let names = ["callees-g1", "callers-f2", "callers-g7", "impact-f1", "query-added", "query-dirty5", "query-f10",
        "query-f3", "query-h1"];
    let mut rows: Vec<(String, String, String)> = names
        .into_iter()
        .filter(|name| !dropped.contains(name))
        .map(|name| match changed.iter().find(|(changed, _, _)| *changed == name) {
            Some((_, worktree, fresh)) => (name.into(), worktree.to_string(), fresh.to_string()),
            None => (name.into(), OK.into(), OK.into()),
        })
        .collect();
    rows.extend(changed.iter().filter(|(name, _, _)| !names.contains(name)).map(|(n, w, f)| (n.to_string(), w.to_string(), f.to_string())));
    rows
}

#[test]
fn zut_judge_answers() {
    let failing = "--- stderr ---\nboom\n--- exit 1 ---\n";
    for (case, answers, want) in [
        ("all nine exit 0 and equal once each root is <root>",
            answers(&[("callers-f2", "g2 /w/wt/src/m2.rs\n--- exit 0 ---\n", "g2 /w/fresh/src/m2.rs\n--- exit 0 ---\n")], &[]),
            [(true, "9 of 9 worktree answers exit 0; failed: []; missing: []; unexpected: []", OPENER),
                (true, "9 of 9 worktree answers equal the fresh index's; differing: []; missing: []; unexpected: []", OPENER)]),
        ("a differing answer, a failed fresh answer and a failed worktree answer; the first failure's site",
            answers(&[("callers-f2", "[1]\n--- exit 0 ---\n", "[2]\n--- exit 0 ---\n"),
                ("impact-f1", OK, failing),
                ("query-h1",
                    "--- stderr ---\n✗ Search failed: the index at /w/wt/.codegraph/tessera.db is an overlay\nmore\n\
                     --- exit 1 ---\n",
                    OK)], &[]),
            [(false, "8 of 9 worktree answers exit 0; failed: [query-h1 (--- exit 1 --- ✗ Search failed: the index at \
                      <root>/.codegraph/tessera.db is an overlay)]; missing: []; unexpected: []", OPENER),
                (false, "6 of 9 worktree answers equal the fresh index's; differing: [callers-f2 (answers differ: \
                         crates/tool-support/src/project/indexed_project_open_overlay.rs:30); impact-f1 (fresh exit is \
                         not 0: crates/tool-support/src/project/indexed_project_open.rs:18); query-h1 (worktree exit is \
                         not 0: crates/tool-support/src/project/open_indexed_project.rs:13)]; missing: []; unexpected: []",
                    MERGED_VIEW)]),
        ("a query missing and one not asked",
            answers(&[("query-extra", OK, OK)], &["callers-g7"]),
            [(false, "9 of 9 worktree answers exit 0; failed: []; missing: [callers-g7]; unexpected: [query-extra]", OPENER),
                (false, "9 of 9 worktree answers equal the fresh index's; differing: []; missing: [callers-g7]; \
                         unexpected: [query-extra]", OPENER)]),
        ("two equal failing answers",
            answers(&[("query-f3", failing, failing)], &[]),
            [(false, "8 of 9 worktree answers exit 0; failed: [query-f3 (--- exit 1 --- boom)]; missing: []; unexpected: []",
                OPENER),
                (false, "8 of 9 worktree answers equal the fresh index's; differing: [query-f3 (worktree exit is not 0: \
                         crates/tool-support/src/project/open_indexed_project.rs:13)]; missing: []; unexpected: []",
                    OPENER)]),
    ] {
        let got = judge_answers(&answers, "/w/wt", "/w/fresh");
        let got: Vec<_> = got.iter().map(|a| (a.id.as_str(), a.pass, a.evidence.as_str(), a.owner.as_str(), a.site.as_str())).collect();
        let want: Vec<_> = ["6b1", "6b2"].into_iter().zip(want).map(|(id, (pass, evidence, site))| (id, pass, evidence, "tools", site)).collect();
        assert_eq!(got, want, "{case}");
    }
}
