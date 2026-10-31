use super::is_process_alive;

#[test]
fn this_process_and_init_are_alive_and_a_reaped_child_is_not() {
    assert!(is_process_alive(std::process::id()));
    assert!(is_process_alive(1));
    assert!(!is_process_alive(0));
    assert!(!is_process_alive(u32::MAX));
    let mut child = std::process::Command::new("true").spawn().unwrap();
    let pid = child.id();
    child.wait().unwrap();
    assert!(!is_process_alive(pid));
}
