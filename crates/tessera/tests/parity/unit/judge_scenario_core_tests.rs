use crate::judge_scenario_core::judge_scenario_core;
use crate::verdict_judgement::VerdictJudgement::{self, Different, Equal, Missing, NotRun};

const GOLDEN: &str = "== edit\nexit 0\nedited: yes\n== core search parityQueueSymbol\n**parityQueueSymbol** (function)\nq.swift:9\n== core callers load\n- run (function) - r.swift:3\n--- exit 0 ---\n";

fn label(title: &str) -> String {
    format!("core {title}")
}

#[test]
fn zut_judge_scenario_core() {
    let six: String = (1..=6).map(|n| format!("- f{n} (function) - s.swift:{n}\n")).collect();
    let cases: Vec<(&str, String, Vec<VerdictJudgement>)> = vec![
        ("same entries in other wording", "== core search parityQueueSymbol\n[{\"node\":{\"name\":\"parityQueueSymbol\",\"filePath\":\"q.swift\",\"startLine\":9}}]\n== core callers load\n**Callers of load (1 found)**\n- run (function) - r.swift:3\n".into(),
            vec![Equal, Equal]),
        ("different entries", "== core search parityQueueSymbol\n**parityQueueSymbol** (function)\nq.swift:10\n== core callers load\n- run (function) - r.swift:3\n- go (function) - g.swift:4\n".into(),
            vec![Different { golden: "parityQueueSymbol q.swift:9".into(), side: "parityQueueSymbol q.swift:10".into() },
                Different { golden: "none".into(), side: "go g.swift:4".into() }]),
        ("more than five, no entries", format!("== core search parityQueueSymbol\nNo results\n== core callers load\n- run (function) - r.swift:3\n{six}"),
            vec![Different { golden: "parityQueueSymbol q.swift:9".into(), side: "none".into() },
                Different { golden: "none".into(), side: "f1 s.swift:1, f2 s.swift:2, f3 s.swift:3, f4 s.swift:4, f5 s.swift:5, +1 more".into() }]),
        ("step not run, step absent", "== core search parityQueueSymbol\nnot run: no -j\n".into(),
            vec![NotRun("no -j".into()), Missing]),
        ("scenario not run", "scenario not run: no worktree support\n".into(),
            vec![NotRun("no worktree support".into()), NotRun("no worktree support".into())]),
    ];
    for (case, side, want) in cases {
        let want: Vec<_> = [label("search parityQueueSymbol"), label("callers load")].into_iter().zip(want).collect();
        assert_eq!(judge_scenario_core(GOLDEN, &side), want, "{case}");
    }
}

#[test]
fn zut_judge_scenario_core_no_entries() {
    let golden = "== core search gone\nNo results found for \"gone\"\n";
    for (case, side, want) in [
        ("identical bodies", golden, Different { golden: "no entries".into(), side: "no entries".into() }),
        ("differing bodies, no entries", "== core search gone\nNo results\n",
            Different { golden: "no entries".into(), side: "no entries".into() }),
    ] {
        assert_eq!(judge_scenario_core(golden, side), vec![(label("search gone"), want)], "{case}");
    }
}
