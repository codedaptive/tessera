mod integration {
    use super::super::unlock_command::unlock_command;
    use ::cli_support::{ServeEnv, ASCII_GLYPHS};
    use ::shared::test_support::TempDir;
    use std::io::Cursor;
    use std::path::Path;

    fn maintenance(command: &str, args: &[&str], cwd: &Path, env: &ServeEnv) -> (i32, String, String) {
        let args = args.iter().map(|a| a.to_string()).collect::<Vec<_>>();
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = crate::index_maintenance_command(command, &args, cwd, env, &ASCII_GLYPHS, &mut Cursor::new(""), &mut out, &mut err);
        (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    fn run(cwd: &Path) -> (i32, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = unlock_command(&[cwd.to_string_lossy().into_owned()], cwd, &ASCII_GLYPHS, &mut out, &mut err);
        (status, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    #[test]
    fn zit_stale_lock_is_removed_and_index_can_run() {
        let tmp = TempDir::new("unlock-index");
        let home = TempDir::new("unlock-index-home");
        let env = ServeEnv { home: Some(home.path.clone()), no_watchdog: Some("1".into()), ppid_poll: Some("0".into()), ..ServeEnv::default() };
        assert_eq!(maintenance("init", &["--yes", tmp.path.to_str().unwrap()], &tmp.path, &env).0, 0);
        let lock = tmp.join(".codegraph/codegraph.lock");
        std::fs::write(&lock, "stale\n").unwrap();
        let (status, out, err) = run(&tmp.path);
        assert_eq!((status, out.as_str(), err.as_str()), (0, "[OK] Removed stale lock artifacts. You can now run indexing again.\n", ""));
        assert!(!lock.exists());
        let (status, _, err) = maintenance("index", &[tmp.path.to_str().unwrap()], &tmp.path, &env);
        assert_eq!(status, 0, "{err}");
    }

    #[test]
    fn zit_unrelated_server_writer_and_rebuild_files_are_untouched() {
        let tmp = TempDir::new("unlock-preserve");
        let home = TempDir::new("unlock-preserve-home");
        let env = ServeEnv { home: Some(home.path.clone()), no_watchdog: Some("1".into()), ppid_poll: Some("0".into()), ..ServeEnv::default() };
        assert_eq!(maintenance("init", &["--yes", tmp.path.to_str().unwrap()], &tmp.path, &env).0, 0);
        std::fs::write(tmp.join(".codegraph/codegraph.lock"), "stale\n").unwrap();
        for (name, bytes) in [("server.pid", "not-a-lock\n"), ("server.sock", "stale\n"), ("writer.pid", "writer\n"), ("rebuild.pid", "rebuild\n")] {
            std::fs::write(tmp.join(&format!(".codegraph/{name}")), bytes).unwrap();
        }
        let (status, out, err) = run(&tmp.path);
        assert_eq!((status, out.as_str(), err.as_str()), (0, "[OK] Removed stale lock artifacts. You can now run indexing again.\n", ""));
        for (name, bytes) in [("server.pid", "not-a-lock\n"), ("server.sock", "stale\n"), ("writer.pid", "writer\n"), ("rebuild.pid", "rebuild\n")] {
            assert_eq!(std::fs::read_to_string(tmp.join(&format!(".codegraph/{name}"))).unwrap(), bytes);
        }
    }

    #[test]
    fn zit_missing_lock_reports_nothing_to_do() {
        let tmp = TempDir::new("unlock-none");
        let home = TempDir::new("unlock-none-home");
        let env = ServeEnv { home: Some(home.path.clone()), no_watchdog: Some("1".into()), ppid_poll: Some("0".into()), ..ServeEnv::default() };
        assert_eq!(maintenance("init", &["--yes", tmp.path.to_str().unwrap()], &tmp.path, &env).0, 0);
        assert_eq!(run(&tmp.path), (0, "[i] No stale lock files found - nothing to do\n".into(), String::new()));
    }
}
