use super::parent_pid;

#[cfg(unix)]
#[test]
fn reads_the_parent_pid_std_reads() {
    assert_eq!(parent_pid(), std::os::unix::process::parent_id());
}

#[cfg(windows)]
#[test]
fn reads_a_parent_other_than_this_process() {
    let parent = parent_pid();
    assert_ne!(parent, 0);
    assert_ne!(parent, std::process::id());
}
