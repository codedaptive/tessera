use super::DAEMON_INTERNAL_ENV;

#[test]
fn names_the_forks_variable() {
    assert_eq!(DAEMON_INTERNAL_ENV, "CODEGRAPH_DAEMON_INTERNAL");
}
