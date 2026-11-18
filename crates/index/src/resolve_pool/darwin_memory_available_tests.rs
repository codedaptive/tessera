use super::darwin_memory_available::darwin_memory_available;

#[test]
fn sums_reclaimable_and_free_pages_from_vm_stat() {
    let sample = "Mach Virtual Memory Statistics: (page size of 16384 bytes)\n\
Pages free:                               12345.\n\
Pages active:                             99999.\n\
Pages inactive:                              100.\n\
Pages speculative:                            20.\n\
Pages purgeable:                               3.\n";
    assert_eq!(darwin_memory_available(sample), Some(204_275_712));
}

#[test]
fn uses_reported_page_size_and_treats_missing_labels_as_zero() {
    let sample = "Mach Virtual Memory Statistics: (page size of 4096 bytes)\n\
Pages free: 10.\nPages inactive: 5.\nPages speculative: 2.\n";
    assert_eq!(darwin_memory_available(sample), Some(69_632));
}

#[test]
fn defaults_page_size_and_matches_labels_only_at_line_start() {
    let sample = "Pages free: 2.\nnot Pages inactive: 900.\n Pages purgeable: 900.\n";
    assert_eq!(darwin_memory_available(sample), Some(32_768));
}

#[test]
fn returns_none_for_no_pages() {
    assert_eq!(darwin_memory_available("garbage text"), None);
    assert_eq!(darwin_memory_available("Pages free: 0.\n"), None);
}
