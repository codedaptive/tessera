use super::pool_shape::pool_shape;
use super::IndexOptions;

#[test]
fn given_values_are_kept() {
    let options = IndexOptions { threads: 3, window: 5, ..IndexOptions::default() };
    assert_eq!(pool_shape(&options), (3, 5));
}

#[test]
fn zeros_take_the_machine_and_four_per_thread() {
    let (threads, window) = pool_shape(&IndexOptions::default());
    assert!(threads >= 1);
    assert_eq!(window, threads * 4);
}
