use crate::done::overlay::judge_answers;

fn row(name: &str, worktree: &str, fresh: &str) -> (String, String, String) {
    (name.into(), worktree.into(), fresh.into())
}

#[test]
fn zut_judge_answers() {
    for (case, answers, want) in [
        ("all exit 0 and equal once each root is <root>",
            vec![row("query-h1", "[]\n--- exit 0 ---\n", "[]\n--- exit 0 ---\n"),
                row("callers-f2", "g2 /w/wt/src/m2.rs\n--- exit 0 ---\n", "g2 /w/fresh/src/m2.rs\n--- exit 0 ---\n")],
            [(true, "2 of 2 worktree answers exit 0; failed: []"),
                (true, "2 of 2 worktree answers equal the fresh index's; differing: []")]),
        ("a failed worktree answer and a differing one",
            vec![row("query-h1",
                    "--- stderr ---\n✗ Search failed: the index at /w/wt/.codegraph/tessera.db is an overlay\nmore\n\
                     --- exit 1 ---\n",
                    "[]\n--- exit 0 ---\n"),
                row("callers-f2", "[1]\n--- exit 0 ---\n", "[2]\n--- exit 0 ---\n")],
            [(false, "1 of 2 worktree answers exit 0; failed: [query-h1 (--- exit 1 --- ✗ Search failed: the index at \
                      <root>/.codegraph/tessera.db is an overlay)]"),
                (false, "0 of 2 worktree answers equal the fresh index's; differing: [query-h1, callers-f2]")]),
    ] {
        let got = judge_answers(&answers, "/w/wt", "/w/fresh");
        let got: Vec<_> = got.iter().map(|a| (a.id.as_str(), a.pass, a.evidence.as_str(), a.owner.as_str(), a.site.as_str())).collect();
        let site = "crates/tool-support/src/project/open_indexed_project.rs:13";
        assert_eq!(got, vec![("6b1", want[0].0, want[0].1, "tools", site), ("6b2", want[1].0, want[1].1, "tools", site)], "{case}");
    }
}
