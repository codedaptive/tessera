use super::end_line_of;
use super::test_support::{with_first, PROGRAM};

#[test]
fn zut_the_one_based_last_line() {
    assert_eq!(with_first(PROGRAM, "procedure_division", end_line_of), 19);
    assert_eq!(with_first(PROGRAM, "copy_statement", end_line_of), 9);
}
