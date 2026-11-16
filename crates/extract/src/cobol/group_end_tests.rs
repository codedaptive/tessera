use super::test_support::{with_first, WRITES};
use super::{group_end, named_children, read_data_items};

/// `WRITES` lines 6-11: `01 WS-A` runs through its 05s and the 88 to line 9, stopping at the 66; `05 FILLER` runs
/// through its 88 to line 8, stopping at the next 05; `01 WS-T`, the last entry, ends on its own line.
#[test]
fn zut_a_group_runs_to_the_entry_that_closes_it() {
    let ends = with_first(WRITES, "working_storage_section", |section| {
        let items = read_data_items(&named_children(section), WRITES);
        [1, 2, 6].map(|i| group_end(items[i].unwrap(), &items[i + 1..]))
    });
    assert_eq!(ends, [9, 8, 11]);
}
