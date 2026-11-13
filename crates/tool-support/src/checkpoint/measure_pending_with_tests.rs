use std::path::PathBuf;

use super::measure_pending_with::measure_pending_with;
use crate::project::test_project::TestProject;
use ::repo_state::PendingChangeCounts;
use ::store::location::database_path;
use ::store::StoreError;

#[test]
fn the_measurement_gets_the_projects_root_and_store() {
    let project = TestProject::new("pending-with-inputs", &[], false);
    let mut seen: Option<(PathBuf, PathBuf)> = None;
    measure_pending_with(&project.open(), |root, store, _| {
        seen = Some((root.to_path_buf(), store.path().to_path_buf()));
        Ok(None)
    });
    assert_eq!(seen, Some((project.root().to_path_buf(), database_path(project.root()))));
}

#[test]
fn pending_sums_added_modified_and_removed() {
    // 4 + 1 + 2 = 7; every proper subset of the kinds sums to something else (4, 1, 2, 5, 6, 3).
    let project = TestProject::new("pending-with-sum", &[], false);
    let counts = PendingChangeCounts { added: 4, modified: 1, removed: 2 };
    assert_eq!(measure_pending_with(&project.open(), |_, _, _| Ok(Some(counts))), Some(7));
}

#[test]
fn no_answer_is_unknown() {
    let project = TestProject::new("pending-with-none", &[], false);
    assert_eq!(measure_pending_with(&project.open(), |_, _, _| Ok(None)), None);
}

#[test]
fn a_failed_measurement_is_unknown() {
    let project = TestProject::new("pending-with-err", &[], false);
    assert_eq!(measure_pending_with(&project.open(), |_, _, _| Err(StoreError::ReadOnly)), None);
}
