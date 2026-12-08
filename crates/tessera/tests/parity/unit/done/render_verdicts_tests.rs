use crate::done::{render_verdicts, RuleVerdict};

fn verdict(
    rule: u8,
    answer: &str,
    line: Option<usize>,
    failure: Option<&str>,
    owner: &str,
) -> RuleVerdict {
    RuleVerdict {
        rule,
        answer: answer.to_string(),
        line,
        failure: failure.map(str::to_string),
        owner: owner.to_string(),
    }
}

#[test]
fn zut_render_verdicts() {
    for (case, item, verdicts, expected) in [
        (
            "all PASS",
            13,
            vec![
                verdict(45, "callers/q1", Some(3), None, "tools a.rs:6"),
                verdict(47, "orphans/q2", None, None, "tools b.rs:9"),
            ],
            "rule 45 callers/q1: PASS (tools a.rs:6)\n\
             rule 47 orphans/q2: PASS (tools b.rs:9)\n\
             done-13: judged 2 answers, 2 PASS, 0 FAIL\n",
        ),
        (
            "a FAIL with a line",
            14,
            vec![verdict(
                49,
                "impact/q3",
                Some(12),
                Some("edge not marked"),
                "tools c.rs:4",
            )],
            "rule 49 impact/q3: FAIL: edge not marked (line 12; tools c.rs:4)\n\
             done-14: judged 1 answers, 0 PASS, 1 FAIL\n",
        ),
        (
            "a FAIL with no line",
            15,
            vec![verdict(
                56,
                "case/cut-short/2",
                None,
                Some("shown as finished"),
                "sync d.rs:20",
            )],
            "rule 56 case/cut-short/2: FAIL: shown as finished (sync d.rs:20)\n\
             done-15: judged 1 answers, 0 PASS, 1 FAIL\n",
        ),
        (
            "two verdicts on one answer count as one answer",
            13,
            vec![
                verdict(
                    45,
                    "affected/q4",
                    Some(1),
                    Some("no completeness line"),
                    "tools e.rs:2",
                ),
                verdict(48, "affected/q4", Some(1), None, "tools f.rs:7"),
            ],
            "rule 45 affected/q4: FAIL: no completeness line (line 1; tools e.rs:2)\n\
             rule 48 affected/q4: PASS (tools f.rs:7)\n\
             done-13: judged 1 answers, 1 PASS, 1 FAIL\n",
        ),
    ] {
        assert_eq!(render_verdicts(item, &verdicts), expected, "{case}");
    }
}
