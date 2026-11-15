use super::open_status_project::open_status_project;
use ::shared::test_support::TempDir;

#[test]
fn rit_missing_index_error_names_database_path() {
    let tmp = TempDir::new("cli-status-open-missing");
    let error = match open_status_project(&tmp.path) {
        Err(error) => error,
        Ok(_) => panic!("opening a missing index must fail"),
    };
    assert!(error.starts_with("Could not open the CodeGraph database at"), "{error}");
    assert!(error.contains(&::store::location::database_path(&tmp.path).display().to_string()), "{error}");
}
