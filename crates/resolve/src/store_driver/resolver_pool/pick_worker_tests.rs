use super::pick_worker::pick_worker;

#[test]
fn zut_the_least_busy_worker_with_a_free_slot_wins_and_ties_go_to_the_lowest_number() {
    assert_eq!(pick_worker(&[0, 0]), Some(0));
    assert_eq!(pick_worker(&[1, 0]), Some(1));
    assert_eq!(pick_worker(&[1, 1, 0, 0]), Some(2));
    assert_eq!(pick_worker(&[2, 1, 1]), Some(1));
}

#[test]
fn zut_no_worker_takes_a_third_chunk() {
    assert_eq!(pick_worker(&[2, 2]), None);
    assert_eq!(pick_worker(&[2, 1]), Some(1));
    assert_eq!(pick_worker(&[]), None);
}
