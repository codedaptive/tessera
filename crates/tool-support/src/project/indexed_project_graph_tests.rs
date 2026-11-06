use crate::shared::Language;
use crate::tools::graph::reader::GraphReader;

use super::test_project::TestProject;

#[test]
fn reads_the_projects_rows_and_its_store() {
    let files = [("a.rs", Language::Rust, 2), ("b.py", Language::Python, 1)];
    let project = TestProject::new("graph", &files, false);
    let opened = project.open();
    assert_eq!(opened.graph().all_files().len(), 2);
    assert_eq!(opened.graph().store().counts().unwrap().nodes, 3);
}
