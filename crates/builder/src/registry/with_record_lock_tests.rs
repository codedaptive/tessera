//! Tests of `with_record_lock`: unit cases at the top level, integration cases in `mod integration` (S-124).

mod integration {
    use std::cell::Cell;
    use std::time::Duration;

    use repo_state::git::temp_dir;

    use super::super::{record_path, with_record_lock};
    use crate::seed::live_holder::LiveHolder;

    #[test]
    fn a_lock_a_live_other_process_holds_is_an_error_and_is_left_byte_for_byte() {
        let dir = temp_dir("record-lock-live-other");
        let root = "/x/worktree";
        let holder = LiveHolder::start();
        let mut name = record_path(&dir, root).into_os_string();
        name.push(".lock");
        let lock = std::path::PathBuf::from(name);
        std::fs::create_dir_all(lock.parent().unwrap()).unwrap();
        let body = format!("{}\n2026-11-13T00:00:00.000Z", holder.pid());
        std::fs::write(&lock, &body).unwrap();
        let ran = Cell::new(false);
        let error = with_record_lock(&dir, root, Duration::from_millis(50), || {
            ran.set(true);
            Ok(())
        })
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            format!("The project registry record of {root} is locked by another process ({})", lock.display())
        );
        assert!(!ran.get(), "nothing runs under another process's lock");
        assert_eq!(std::fs::read_to_string(&lock).unwrap(), body);
    }
}
