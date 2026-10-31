use super::supervision_lost_reason;

#[test]
fn a_changed_parent_or_a_dead_host_is_lost_and_nothing_else_is() {
    let alive = |_: u32| true;
    let dead = |_: u32| false;
    assert_eq!(supervision_lost_reason(10, 10, None, &dead), None);
    assert_eq!(supervision_lost_reason(10, 10, Some(20), &alive), None);
    assert_eq!(
        supervision_lost_reason(10, 1, Some(20), &alive).as_deref(),
        Some("ppid 10 -> 1")
    );
    assert_eq!(
        supervision_lost_reason(10, 10, Some(20), &dead).as_deref(),
        Some("host pid 20 exited")
    );
}
