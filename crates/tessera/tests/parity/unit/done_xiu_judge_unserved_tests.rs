use super::done_xiu_support::answers;
use crate::done::xiu::judge_unserved;
use crate::done::xiu::XiuOutcome::{Fail, Pass};
use crate::done::xiu::XiuOwner::{OrphanedBy, ParseCheck, Registry};

#[test]
fn zut_judge_unserved() {
    let set = answers(&[], &[("c1", r#"{"module_path":"crate::shapes"}"#), ("b3", r#"{"orphaned":[{"id":"src/other.rs::helper"}]}"#)], &[]);
    let not_listed = ("not listed", Fail);
    for (case, listed, b3_owner, want) in [
        ("nothing listed", vec![], Registry, [not_listed; 7]),
        ("B3 listed", vec!["codegraph_orphaned_by"], OrphanedBy,
            [not_listed, not_listed, not_listed, ("src/other.rs::helper orphaned", Pass), not_listed, not_listed, not_listed]),
        (
            "A3 and C1 listed, only c1 answered",
            vec!["codegraph_parse_check", "codegraph_module_path"],
            Registry,
            [("no answer for a3", Fail), not_listed, not_listed, not_listed, ("crate::shapes", Pass), not_listed, not_listed],
        ),
    ] {
        let listed: Vec<String> = listed.into_iter().map(String::from).collect();
        let got: Vec<_> = judge_unserved(&set, &listed)
            .into_iter()
            .map(|v| (v.id, v.spec_line, v.answer, v.outcome, v.owner))
            .collect();
        let rows = [
            ("A3-answer", ":17", ParseCheck),
            ("B1-answer", ":22-25", Registry),
            ("B2-answer", ":27-29", Registry),
            ("B3-answer", ":31", b3_owner),
            ("C1-answer", ":35", Registry),
            ("C2-answer", ":36", Registry),
            ("C3-answer", ":37-39", Registry),
        ];
        let want: Vec<_> = rows
            .into_iter()
            .zip(want)
            .map(|((id, line, owner), (answer, outcome))| (id.to_string(), line, answer.to_string(), outcome, owner))
            .collect();
        assert_eq!(got, want, "{case}");
    }
}
