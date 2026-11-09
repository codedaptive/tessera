use super::daemon_command;
use ::cli_support::ServeEnv;
use ::cli_support::ASCII_GLYPHS;
use ::server_host::daemon::Daemon;
use ::server_host::daemon::ServerPaths;
use ::server_host::engine::Engine;
use ::server_core::projects::open_fake_project;
use ::server_core::projects::OpenProjects;
use ::server_core::protocol::ToolRegistry;
use ::shared::test_repo::TempDir;

fn run(args: &[&str], env: &ServeEnv) -> (i32, String, String) {
    let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = daemon_command(&args, env, &ASCII_GLYPHS, &mut out, &mut err);
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

#[test]
fn ansi_no_server_colors_info_in_status_and_stop() {
    let tmp = TempDir::new("daemon-ansi");
    let g = ::cli_support::Glyphs { colors: ::cli_support::ANSI_COLORS, ..::cli_support::UNICODE_GLYPHS };
    for args in [vec![], vec!["--stop".to_string()]] {
        let mut out = Vec::new();
        assert_eq!(daemon_command(&args, &env_for(&tmp.join("missing")), &g, &mut out, &mut Vec::new()), 0);
        assert_eq!(String::from_utf8(out).unwrap(), "\x1b[34mℹ\x1b[0m No CodeGraph server running.\n");
    }
}

#[test]
fn ansi_bad_state_dir_colors_error_glyph() {
    let g = ::cli_support::Glyphs { colors: ::cli_support::ANSI_COLORS, ..::cli_support::UNICODE_GLYPHS };
    let mut err = Vec::new();
    assert_eq!(daemon_command(&[], &env_for(std::path::Path::new("relative")), &g, &mut Vec::new(), &mut err), 1);
    assert!(String::from_utf8(err).unwrap().starts_with("\x1b[31m✗\x1b[0m Failed to reach the CodeGraph server: "));
}

fn env_for(state: &std::path::Path) -> ServeEnv {
    ServeEnv {
        state_dir: Some(state.display().to_string()),
        ..ServeEnv::default()
    }
}

#[test]
fn shows_the_running_server_or_says_there_is_none() {
    let _measurements = ::repo_state::measurement_test_lock();
    let tmp = TempDir::new("daemon-cmd");
    let (code, out, _) = run(&[], &env_for(&tmp.join("missing")));
    assert_eq!(
        (code, out.as_str()),
        (0, "[i] No CodeGraph server running.\n")
    );
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let engine = Engine::new(
        ToolRegistry::new(),
        OpenProjects::new(open_fake_project(), None),
    );
    let daemon = Daemon::start(&paths, engine, "1.2.3", None).unwrap();
    let (code, out, _) = run(&[], &env_for(&tmp.path));
    assert_eq!(code, 0);
    let lines: Vec<&str> = out.lines().collect();
    assert!(
        lines[0].starts_with(&format!("pid {}  v1.2.3  up ", std::process::id())),
        "{out}"
    );
    assert_eq!(
        lines[1],
        format!("socket: {}", daemon.socket_path.display())
    );
    assert_eq!(
        lines[2],
        format!("state dir: {}", paths.state_dir.display())
    );
    daemon.stop();
}

#[test]
fn a_bad_state_dir_or_an_unknown_option_fails() {
    let (code, _, err) = run(&[], &env_for(std::path::Path::new("relative")));
    assert_eq!(code, 1);
    assert!(
        err.starts_with("[ERR] Failed to reach the CodeGraph server: "),
        "{err}"
    );
    let tmp = TempDir::new("daemon-cmd-opt");
    let (code, _, err) = run(&["--stopp"], &env_for(&tmp.path));
    assert_eq!(
        (code, err.as_str()),
        (1, "error: unknown option '--stopp'\n")
    );
}

#[test]
fn stop_with_no_server_says_so_and_a_holder_it_cannot_prove_is_left_running() {
    let tmp = TempDir::new("daemon-stop");
    let (code, out, _) = run(&["--stop"], &env_for(&tmp.path));
    assert_eq!(
        (code, out.as_str()),
        (0, "[i] No CodeGraph server running.\n")
    );
    let paths = ServerPaths::for_state_dir(&tmp.path).unwrap();
    let lock = ::server_host::daemon::ServerLock {
        pid: std::process::id(),
        version: "1.0.0".into(),
        socket_path: tmp.join("nothing.sock").display().to_string(),
        started_at: 1,
        state_dir: paths.state_dir.display().to_string(),
        state_id: paths.state_id.clone(),
    };
    std::fs::write(&paths.pid_file, lock.encode()).unwrap();
    let (code, _, err) = run(&["--stop"], &env_for(&tmp.path));
    assert_eq!(code, 1);
    assert_eq!(
        err,
        format!(
            "[ERR] Process {} holds the server lock but did not answer as the CodeGraph server, so it was left \
             running. If it is not a CodeGraph server, delete the stale server.pid in the state dir.\n",
            std::process::id()
        )
    );
}
