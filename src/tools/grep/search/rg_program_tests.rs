use super::rg_program::rg_program;

#[test]
fn explicit_path_precedes_environment_even_when_empty() {
    assert_eq!(rg_program(Some(""), Some("env-rg")), "");
    assert_eq!(rg_program(Some("custom"), Some("env-rg")), "custom");
}

#[test]
fn environment_precedes_default_even_when_empty() {
    assert_eq!(rg_program(None, Some("")), "");
    assert_eq!(rg_program(None, Some("env-rg")), "env-rg");
    assert_eq!(rg_program(None, None), "rg");
}
