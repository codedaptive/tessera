use super::PROJECT_IDLE_ENV;

#[test]
fn names_the_forks_variable() {
    assert_eq!(PROJECT_IDLE_ENV, "CODEGRAPH_PROJECT_IDLE_TIMEOUT_MS");
}
