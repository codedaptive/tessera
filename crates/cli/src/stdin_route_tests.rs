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
    use std::io::Read;
    use std::path::{Path, PathBuf};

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

    /// A project folder holding an empty index file: the CLI picks a folder by the file alone, so `affected` gets
    /// past its not-initialized check without opening anything.
    fn picked_project() -> TempDir {
        let dir = TempDir::new("cli-stdin-route");
        let db = database_path(&dir.path);
        std::fs::create_dir_all(db.parent().unwrap()).unwrap();
        std::fs::write(&db, "").unwrap();
        dir
    }

    /// A folder under `/private/tmp`, outside the home folder that holds the machine state folder `~/.codegraph`, with
    /// no index file in it or above it (asserted below), so a command started there finds no index. It is never
    /// created: the CLI's pick only looks for the index file.
    fn unindexed_folder() -> PathBuf {
        let folder = PathBuf::from(format!("/private/tmp/tessera-cli-stdin-route-{}", std::process::id()));
        assert!(folder.ancestors().all(|dir| !database_path(dir).exists()), "{} is under an index", folder.display());
        folder
    }

    #[test]
    fn rit_affected_reaches_the_affected_command() {
        let (code, out, err) = routed("affected", &["--help"], Path::new("/"), &mut std::io::empty());
        assert_eq!((code, err.as_str()), (0, ""));
        assert!(out.starts_with("Usage: tessera affected [options] [files...]\n"), "{out}");
    }

    /// Neither half reaches a server: under `--stdin` the failed read ends the command before it asks one, and
    /// with no index the command answers not-initialized itself.
    #[test]
    fn rit_affected_reads_stdin_under_the_flag_and_answers_not_initialized_without_an_index() {
        let project = picked_project();
        let (code, _, err) = routed("affected", &["--stdin"], &project.path, &mut FailingStdin);
        assert_eq!(code, 1);
        assert!(err.contains("Affected analysis failed: stdin probe"), "{err}");
        let folder = unindexed_folder();
        let (code, out, err) = routed("affected", &["src/a.rs"], &folder, &mut FailingStdin);
        assert_eq!((code, out.as_str()), (1, ""), "{err}");
        assert_eq!(err, format!("[ERR] CodeGraph not initialized in {}\n", folder.display()));
    }
}
