//! Which command a word reaches, read from what that command prints: the routing and the real commands together.

use super::cwd_route::cwd_route;

#[test]
fn zut_words_that_are_not_cwd_commands_have_no_route() {
    for word in ["index", "serve", "bogus", "-x", "--help"] {
        assert!(cwd_route(word, &[]).is_none(), "{word}");
    }
}

mod integration {
    use super::super::cwd_route::cwd_route;
    use ::cli_support::ASCII_GLYPHS;
    use std::path::Path;

    /// Runs what `word args` routes to, as `tessera` would, and returns its exit code, stdout and stderr.
    fn routed(word: &str, args: &[&str]) -> (i32, String, String) {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        let (named, args) = cwd_route(word, &args).unwrap_or_else(|| panic!("{word} has no route"));
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = named(&args, Path::new("/tessera-cli-route-tests-no-index"), &ASCII_GLYPHS, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    #[test]
    fn rit_every_version_spelling_prints_exactly_the_version() {
        // Fork 4fdda779 __tests__/cli-version.test.ts: version, -v, -version, --version and -V.
        let version = format!("{}\n", env!("CARGO_PKG_VERSION"));
        for spelling in ["version", "-v", "-version", "--version", "-V"] {
            assert_eq!(routed(spelling, &[]), (0, version.clone(), String::new()), "{spelling}");
        }
    }

    #[test]
    fn rit_the_version_flags_ignore_what_follows_but_the_subcommand_does_not() {
        // The fork intercepts -v and -version before parsing (codegraph.ts:170-173); `version` takes no arguments.
        let version = format!("{}\n", env!("CARGO_PKG_VERSION"));
        assert_eq!(routed("-v", &["extra"]), (0, version.clone(), String::new()));
        assert_eq!(routed("--version", &["--bogus"]), (0, version, String::new()));
        let (code, out, err) = routed("version", &["extra"]);
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.starts_with("error: too many arguments for 'version'"), "{err}");
    }

    #[test]
    fn rit_unlock_reaches_the_unlock_command() {
        let (code, out, err) = routed("unlock", &["--help"]);
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(out.starts_with("Usage: tessera unlock [options] [path]\n"), "{out}");
    }

    #[test]
    fn rit_grep_blast_and_suspects_reach_their_tool_forms() {
        let (code, out, err) = routed("grep", &[]);
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.contains("usage: tessera grep <pattern>"), "{err}");
        let (code, out, err) = routed("blast", &["foo"]);
        assert_eq!((code, out.as_str()), (1, ""));
        assert_eq!(err, "error: too many arguments for 'blast'. Expected 0 arguments but got 1.\n");
        let (code, out, err) = routed("suspects", &[]);
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.starts_with("✗ No CodeGraph index at or above /tessera-cli-route-tests-no-index."), "{err}");
    }

    #[test]
    fn rit_orphans_reaches_its_tool_form() {
        // Before the route, orphans was an unknown command, so reaching the no-index line on a folder with no index
        // (the shared lookup `open_tool_form_project`, which orphans calls after its `--base` check) proves the route.
        let (code, out, err) = routed("orphans", &["--base", "main"]);
        assert_eq!((code, out.as_str()), (1, ""));
        assert!(err.starts_with("✗ no CodeGraph index at /tessera-cli-route-tests-no-index"), "{err}");
    }

    #[test]
    fn rit_implementations_and_cycles_reach_their_commands() {
        let (code, out, err) = routed("implementations", &["--help"]);
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(out.starts_with("Usage: tessera implementations [options] <symbol>\n"), "{out}");
        let (code, out, err) = routed("cycles", &["--help"]);
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(out.starts_with("Usage: tessera cycles [options] [path]\n"), "{out}");
    }

    #[test]
    fn rit_explore_and_context_reach_their_commands() {
        // Before the routes both were unknown commands; each prints its own commander usage line.
        let (code, out, err) = routed("explore", &["--help"]);
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(out.starts_with("Usage: tessera explore [options] <query...>\n"), "{out}");
        let (code, out, err) = routed("context", &["--help"]);
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(out.starts_with("Usage: tessera context [options] <task...>\n"), "{out}");
    }

    #[test]
    fn rit_status_and_checkpoint_keep_their_own_commands() {
        let (_, status_help, _) = routed("status", &["--help"]);
        let (_, checkpoint_help, _) = routed("checkpoint", &["--help"]);
        assert!(status_help.starts_with("Usage: tessera status"), "{status_help}");
        assert!(checkpoint_help.starts_with("Usage: tessera checkpoint"), "{checkpoint_help}");
    }
}
