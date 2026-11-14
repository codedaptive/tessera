use super::process_env::process_env;

// These tests read the environment only, never set it, so they cannot disturb tests running beside them.

#[test]
fn a_variable_the_process_has_is_read() {
    let path = process_env("PATH");
    assert!(path.is_some_and(|value| !value.is_empty()), "PATH was not read");
}

#[test]
fn a_variable_the_process_lacks_is_none() {
    assert_eq!(process_env("TESSERA_UNSET_VARIABLE_FOR_PROCESS_ENV_TEST"), None);
}
