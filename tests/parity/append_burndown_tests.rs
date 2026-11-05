//! Appending a burn-down row to the PARITY_BURNDOWN file: the table header goes first only when the file is new or
//! empty, so a series of runs builds one table with one header.
use crate::append_burndown::append_burndown;
use crate::test_dir::TestDir;

const HEADER: &str = "| date | commit | status | files | search | callers | callees | impact | node | K-28 |\n\
                      |---|---|---|---|---|---|---|---|---|---|\n";
const ROW1: &str = "| 2026-11-04 | 7e5457a | status 0/1 | files 0/0 | search 3/4 | callers 1/3 | callees 0/0 | impact 3/3 | node 2/6 | K-28 4 |\n";
const ROW2: &str = "| 2026-11-05 | 8f6a0b1 | status 0/1 | files 0/5 | search 1/4 | callers 0/3 | callees 0/2 | impact 1/3 | node 0/6 | K-28 1 |\n";

#[test]
fn append_burndown_to_a_new_file_writes_the_header_then_the_row() {
    let dir = TestDir::new("burndown-new");
    append_burndown(&dir.path.join("burndown.md"), ROW1).unwrap();
    assert_eq!(dir.read("burndown.md"), format!("{HEADER}{ROW1}"));
}

#[test]
fn append_burndown_to_an_empty_file_writes_the_header_then_the_row() {
    let dir = TestDir::new("burndown-empty");
    dir.write("burndown.md", "");
    append_burndown(&dir.path.join("burndown.md"), ROW1).unwrap();
    assert_eq!(dir.read("burndown.md"), format!("{HEADER}{ROW1}"));
}

#[test]
fn append_burndown_to_a_table_appends_the_row_alone() {
    let dir = TestDir::new("burndown-more");
    let file = dir.path.join("burndown.md");
    append_burndown(&file, ROW1).unwrap();
    append_burndown(&file, ROW2).unwrap();
    assert_eq!(dir.read("burndown.md"), format!("{HEADER}{ROW1}{ROW2}"));
}
