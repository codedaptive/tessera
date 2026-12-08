use crate::done::freshness::{judge_copied_in, CaseFiles};

const A: &str = "4e076e80da2779acfb84086b17f6173b0df5568e";
const B: &str = "df3fc82950efc58845d02ebd864e6bc5e9772db9";

fn answer(revision: &str, writes: u64) -> String {
    format!("- a (method) - a.swift:3\n\nComplete.\nIndex: {revision} write {writes}\n--- exit 0 ---\n")
}

fn case(before: &str, first: String, fresh: String) -> CaseFiles {
    let facts = [("a", A), ("b", B), ("wt-indexed-before", before)];
    let steps = [("main", answer(A, 1)), ("first", first), ("fresh", fresh)];
    CaseFiles {
        case: "copied-in".into(),
        steps: steps.into_iter().map(|(step, text)| (step.to_string(), text)).collect(),
        facts: facts.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect(),
    }
}

#[test]
fn zut_judge_copied_in() {
    for (name, case, expected) in [
        ("spec: the sibling's state until the catch-up, then its own", case("no", answer(A, 1), answer(B, 2)), [None, None, None]),
        ("caught up before the first answer: a higher count", case("no", answer(B, 2), answer(B, 2)), [None, None, None]),
        (
            "its own revision at the copied count",
            case("no", answer(B, 1), answer(B, 2)),
            [None, Some("names its own df3fc82 at the copied write 1"), None],
        ),
        (
            "a revision that is neither",
            case("no", answer("1234567", 1), answer(A, 1)),
            [None, Some("names 1234567 write 1"), Some("the fresh call names 4e076e80")],
        ),
        (
            "an index there before the first call",
            case("yes", answer(A, 1), answer(B, 2)),
            [None, Some("the worktree had an index before its first call"), None],
        ),
    ] {
        let verdicts = judge_copied_in(&case);
        let answers: Vec<&str> = verdicts.iter().map(|verdict| verdict.answer.as_str()).collect();
        assert_eq!(answers, ["case/copied-in/main", "case/copied-in/first", "case/copied-in/fresh"], "{name}");
        for (verdict, want) in verdicts.iter().zip(expected) {
            match (&verdict.failure, want) {
                (None, None) => {}
                (Some(why), Some(words)) => assert!(why.starts_with(words), "{name}: {why}"),
                (got, want) => panic!("{name}: {}: failure {got:?}, expected {want:?}", verdict.answer),
            }
        }
    }
}
