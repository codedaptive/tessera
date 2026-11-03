#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
#[test]
fn contract() {
    let mut d = diag();
    d.finish_empty("no relevant code");
    assert_eq!(d.build_report("", 0, 0, 0)["note"], "no relevant code");
}
