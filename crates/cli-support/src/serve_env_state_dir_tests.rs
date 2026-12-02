use super::ServeEnv;
use std::path::PathBuf;

const IGNORED: &str = "CODEGRAPH_NO_DAEMON is ignored: this command answers through the CodeGraph server.\n";

#[test]
fn zut_state_dir_for_serve_says_no_daemon_is_ignored_and_names_a_bad_state_dir() {
    // (no_daemon, state_dir, xdg_state_home, home, stderr, Ok path, or text the Err contains)
    let rows: [(Option<&str>, Option<&str>, Option<&str>, Option<&str>, &str, Result<&str, &str>); 4] = [
        (Some(""), Some("/nx-codegraph/state"), None, Some("/h"), IGNORED, Ok("/nx-codegraph/state")),
        (None, Some("/nx-codegraph/state"), None, Some("/h"), "", Ok("/nx-codegraph/state")),
        (None, Some("relative/state"), None, Some("/h"), "", Err("(it is \"relative/state\")")),
        (None, None, None, None, "", Err("set CODEGRAPH_STATE_DIR")),
    ];
    for (no_daemon, state, xdg, home, stderr, expected) in rows {
        let row = format!("{no_daemon:?} {state:?} {xdg:?} {home:?}");
        let env = ServeEnv {
            no_daemon: no_daemon.map(String::from),
            state_dir: state.map(String::from),
            xdg_state_home: xdg.map(String::from),
            home: home.map(PathBuf::from),
            ..ServeEnv::default()
        };
        let mut err = Vec::new();
        let got = env.state_dir_for_serve(&mut err);
        assert_eq!(String::from_utf8(err).unwrap(), stderr, "{row}");
        match expected {
            Ok(path) => assert_eq!(got, Ok(PathBuf::from(path)), "{row}"),
            Err(part) => assert!(got.as_ref().is_err_and(|why| why.contains(part)), "{row}: {got:?}"),
        }
    }
}
