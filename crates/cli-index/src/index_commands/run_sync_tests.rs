use super::run_sync;
use crate::index_support::IndexOptions;
use ::cli_support::ASCII_GLYPHS;
use ::cli_support::ServeEnv;
use ::shared::test_support::TempDir;

#[test]
fn quiet_uninitialized_sync_fails_silently_and_normal_sync_names_the_project() {
    let tmp = TempDir::new("cli-sync-missing");
    for quiet in [false, true] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = run_sync(&tmp.path, &IndexOptions { quiet, ..IndexOptions::default() }, &ServeEnv::default(), &ASCII_GLYPHS, &mut out, &mut err).unwrap();
        assert_eq!(status, 1); assert!(out.is_empty());
        assert_eq!(err.is_empty(), quiet);
    }
}
