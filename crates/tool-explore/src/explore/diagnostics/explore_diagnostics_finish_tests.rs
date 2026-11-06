#[allow(unused_imports)]
use super::explore_diagnostics_tests::diag;
#[test]
fn contract() {
    let mut d = diag();
    d.finish("", 0, 10, 0);
    assert_eq!(d.build_report("", 0, 10, 0)["envelope"]["sourceShare"], 0.0);
}
