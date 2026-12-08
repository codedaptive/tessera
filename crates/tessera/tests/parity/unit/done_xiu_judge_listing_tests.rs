use crate::done::xiu::judge_listing;
use crate::done::xiu::XiuOutcome::{Fail, Pass};
use crate::done::xiu::XiuOwner::{ParseCheck, Registry};

#[test]
fn zut_judge_listing() {
    let listed: Vec<String> =
        ["codegraph_explore", "codegraph_symbol", "codegraph_changed"].into_iter().map(String::from).collect();
    let got: Vec<_> = judge_listing(&listed)
        .into_iter()
        .map(|verdict| (verdict.id, verdict.spec_line, verdict.outcome, verdict.owner))
        .collect();
    let want = [
        ("A1-listed", ":13", Pass, Registry),
        ("A2-listed", ":16", Fail, Registry),
        ("A3-listed", ":17", Fail, ParseCheck),
        ("A4-listed", ":18", Pass, Registry),
        ("B1-listed", ":22", Fail, Registry),
        ("B2-listed", ":27", Fail, Registry),
        ("B3-listed", ":31", Fail, Registry),
        ("C1-listed", ":35", Fail, Registry),
        ("C2-listed", ":36", Fail, Registry),
        ("C3-listed", ":37", Fail, Registry),
    ];
    assert_eq!(got, want.map(|(id, line, outcome, owner)| (id.to_string(), line, outcome, owner)));
}
