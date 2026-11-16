use super::HOUSEKEEPING_INTERVAL_ENV;

#[test]
fn zut_the_variable_has_the_forks_name() {
    assert_eq!(HOUSEKEEPING_INTERVAL_ENV, "CODEGRAPH_HOUSEKEEPING_INTERVAL_MS");
}
