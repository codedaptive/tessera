use crate::done::freshness::{judge_cut_short, CaseFiles};

fn case(facts: &[(&str, &str)], answer: &str) -> CaseFiles {
    CaseFiles {
        case: "cut-short".into(),
        steps: ["callers-text", "callers-json"].iter().map(|step| (step.to_string(), answer.to_string())).collect(),
        facts: facts.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect(),
    }
}

#[test]
fn zut_judge_cut_short() {
    let killed = [("killed", "yes")];
    for (name, case, expected) in [
        (
            "spec: incomplete-index from the half-built index",
            case(&killed, "- (no callers found in the index)\n\nMay be missing edges: the index's last build or sync did not finish\nIndex: no revision write 0\n--- exit 0 ---\n"),
            vec![("case/cut-short/callers-text", None), ("case/cut-short/callers-json", None)],
        ),
        (
            "the next job finished first: a finished state",
            case(&killed, "- a (method) - a.swift:3\n\nComplete.\nIndex: 4e076e8 write 1\n--- exit 0 ---\n"),
            vec![("case/cut-short/callers-text", None), ("case/cut-short/callers-json", None)],
        ),
        (
            "a half-built index answered as finished",
            case(&killed, "- (no callers found in the index)\n\nComplete.\nIndex: no revision write 0\n--- exit 0 ---\n"),
            vec![
                ("case/cut-short/callers-text", Some("a half-built index answered as finished")),
                ("case/cut-short/callers-json", Some("a half-built index answered as finished")),
            ],
        ),
        (
            "the kill could not be made",
            case(&[("killed", "no"), ("why", "the build may have finished first")], ""),
            vec![("case/cut-short/index", Some("the build could not be cut short: the build may have finished first"))],
        ),
    ] {
        let got: Vec<_> = judge_cut_short(&case)
            .into_iter()
            .map(|verdict| {
                assert_eq!(verdict.rule, 56, "{name}");
                (verdict.answer, verdict.failure)
            })
            .collect();
        assert_eq!(got.len(), expected.len(), "{name}: {got:?}");
        for ((answer, failure), (want_answer, want)) in got.iter().zip(expected) {
            assert_eq!(answer, want_answer, "{name}");
            match (failure, want) {
                (None, None) => {}
                (Some(why), Some(words)) => assert!(why.starts_with(words), "{name}: {why}"),
                (got, want) => panic!("{name}: {answer}: failure {got:?}, expected {want:?}"),
            }
        }
    }
}
