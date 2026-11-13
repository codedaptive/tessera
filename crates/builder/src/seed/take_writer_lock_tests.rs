//! Tests of `take_writer_lock`: unit cases at the top level, integration cases in `mod integration` (S-124).

mod integration {
    use host_lock::writer::{writer_pid_path, WRITER_LOCK_FILE};
    use repo_state::git::temp_dir;

    use super::super::live_holder::LiveHolder;
    use super::super::take_writer_lock::take_writer_lock;

    #[test]
    fn a_lock_a_live_other_process_holds_is_a_miss_and_stays_its_own() {
        let dir = temp_dir("take-lock-live-other");
        let root = dir.join("worktree");
        let holder = LiveHolder::start();
        let record = holder.holds_writer_lock(&root);
        assert_eq!(take_writer_lock(&root), Ok(false));
        assert_eq!(std::fs::read(writer_pid_path(&root, WRITER_LOCK_FILE)).unwrap(), record);
    }
}
