//! Which command a word reaches with stdin, read from what that command prints and what it reads.

use super::stdin_route::stdin_route;

#[test]
fn zut_words_that_are_not_stdin_commands_have_no_route() {
    for word in ["explore", "context", "status", "bogus", "--stdin"] {
        assert!(stdin_route(word).is_none(), "{word}");
    }
}

mod integration {
    use super::super::stdin_route::stdin_route;
    use ::cli_support::ASCII_GLYPHS;
    use ::shared::test_support::TempDir;
    use ::store::location::database_path;
    use ::store::Store;
    use std::io::Read;
    use std::path::Path;

    /// Stdin that fails every read with "stdin probe", so a command that reads it reports that.
    struct FailingStdin;

    impl Read for FailingStdin {
        fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
            Err(std::io::Error::other("stdin probe"))
        }
    }

    /// Runs what `word args` routes to from `cwd` on stdin `input`; its exit code, stdout and stderr.
    fn routed(word: &str, args: &[&str], cwd: &Path, input: &mut dyn Read) -> (i32, String, String) {
        let args: Vec<String> = args.iter().map(|a| a.to_string()).collect();
        let named = stdin_route(word).unwrap_or_else(|| panic!("{word} has no route"));
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = named(&args, cwd, &ASCII_GLYPHS, input, &mut out, &mut err);
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    /// A project folder holding an empty index, so `affected` gets past its not-initialized check.
    fn indexed_project() -> TempDir {
        let dir = TempDir::new("cli-stdin-route");
        let db = database_path(&dir.path);
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        drop(Store::open_writer(&db).unwrap());
        dir
    }

    #[test]
    fn rit_affected_reaches_the_affected_command() {
        let (code, out, err) = routed("affected", &["--help"], Path::new("/"), &mut std::io::empty());
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(out.starts_with("Usage: tessera affected [options] [files...]\n"), "{out}");
    }

    #[test]
    fn rit_affected_reads_the_stdin_it_is_given_only_under_the_stdin_flag() {
        let project = indexed_project();
        let (code, _, err) = routed("affected", &["--stdin"], &project.path, &mut FailingStdin);
        assert_eq!(code, 1);
        assert!(err.contains("Affected analysis failed: stdin probe"), "{err}");
        let (code, _, err) = routed("affected", &["src/a.rs"], &project.path, &mut FailingStdin);
        assert_eq!(code, 0, "{err}");
        assert!(!err.contains("stdin probe"), "{err}");
    }
}
