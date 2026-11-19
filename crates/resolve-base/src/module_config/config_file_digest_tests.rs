use super::config_file_digest;

#[test]
fn zut_config_file_digest_go_module_path() {
    assert_eq!(config_file_digest("go.mod", "module example.com/app\ngo 1.21\n"), "f1dcc2e54bf34dda");
}

#[test]
fn zut_config_file_digest_nested_go_module_path() {
    assert_eq!(config_file_digest("svc/go.mod", "module example.com/app\n"), "f1dcc2e54bf34dda");
}

#[test]
fn zut_config_file_digest_go_comment_without_directive() {
    assert_eq!(config_file_digest("go.mod", "// module example.com/app\n"), "e3b0c44298fc1c14");
}

#[test]
fn zut_config_file_digest_quoted_go_module_path() {
    assert_eq!(config_file_digest("go.mod", "module \"example.com/app\"\n"), "f1dcc2e54bf34dda");
}

#[test]
fn zut_config_file_digest_tsconfig_dispatch() {
    let text = r#"{"extends":"./base.json","compilerOptions":{"baseUrl":".","paths":{"@a/*":["src/a/*"]}}}"#;
    assert_eq!(config_file_digest("tsconfig.json", text), "0051c2d1f90c89a8");
}
