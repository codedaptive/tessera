use super::automatic_pool_size::automatic_pool_size;
use super::pool_machine::PoolMachine;

#[test]
fn cpu_limit_leaves_one_core_and_caps_at_four() {
    for (available_parallelism, expected) in
        [(0, None), (1, None), (2, None), (3, Some(2)), (8, Some(4)), (64, Some(4))]
    {
        let machine = PoolMachine { available_parallelism, memory_budget: 68_719_476_736, db_size_bytes: 0 };
        assert_eq!(automatic_pool_size(&machine), expected, "parallelism {available_parallelism}");
    }
}

#[test]
fn memory_limit_uses_seventy_percent_and_requires_two_workers() {
    for (memory_budget, expected) in [(1_073_741_824, Some(2)), (536_870_912, None), (0, None)] {
        let machine = PoolMachine { available_parallelism: 8, memory_budget, db_size_bytes: 0 };
        assert_eq!(automatic_pool_size(&machine), expected, "budget {memory_budget}");
    }
}

#[test]
fn worker_estimate_scales_with_database_and_has_upper_cap() {
    let scaled = PoolMachine { available_parallelism: 8, memory_budget: 2_147_483_648, db_size_bytes: 2_684_354_560 };
    let capped = PoolMachine { available_parallelism: 8, memory_budget: 8_589_934_592, db_size_bytes: 10_737_418_240 };
    assert_eq!(automatic_pool_size(&scaled), Some(2));
    assert_eq!(automatic_pool_size(&capped), Some(3));
}
