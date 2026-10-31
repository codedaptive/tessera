use super::state_dir;
use crate::server::test_repo::TempDir;
use std::path::Path;

#[test]
fn the_variable_names_the_state_dir_canonically_even_before_it_exists() {
    let tmp = TempDir::new("state-dir");
    let raw = format!("{}/x/../state/", tmp.path.display());
    assert_eq!(state_dir(Some(&raw), None), Ok(tmp.join("state")));
}

#[test]
fn unset_or_empty_is_codegraph_under_home() {
    let tmp = TempDir::new("state-home");
    let want = Ok(tmp.join(".codegraph"));
    assert_eq!(state_dir(None, Some(&tmp.path)), want);
    assert_eq!(state_dir(Some(""), Some(&tmp.path)), want);
    assert!(state_dir(None, None).is_err());
}

#[test]
fn a_relative_value_is_refused_never_resolved() {
    assert_eq!(
        state_dir(Some("rel/dir"), Some(Path::new("/home/u"))),
        Err("CODEGRAPH_STATE_DIR must be an absolute path (it is \"rel/dir\"); set it to an absolute path, or unset it to use ~/.codegraph.".to_string())
    );
}
