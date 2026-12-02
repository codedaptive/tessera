#[test]
fn zut_the_resolving_tail_requires_the_linking_line() {
    assert_eq!(
        after_resolving_tail("Resolving refs...\n|\n*  Indexed 1 files\n|\n•  Done"),
        None
    );
    assert_eq!(
        after_resolving_tail("Resolving refs...\nLinking dynamic dispatch...\n|\n*  Indexed 1 files\n|\n•  Done"),
        Some("Done")
    );
    assert_eq!(
        after_resolving_tail("Parsing code...\nResolving refs...\n|\n*  Indexed 1 files\n|\n•  "),
        None
    );
    assert_eq!(
        after_resolving_tail("Parsing code...\nResolving refs...\nLinking dynamic dispatch...\n|\n*  Indexed 1 files\n|\n•  "),
        Some("")
    );
    assert_eq!(
        after_resolving_tail("Resolving refs...\nStoring...\n|\n*  Indexed 1 files\n|\n•  "),
        None
    );
    assert_eq!(
        after_resolving_tail("Resolving refs...\nLinking dynamic dispatch...\nLinking dynamic dispatch...\n|\n*  Indexed 1 files\n|\n•  "),
        None
    );
    assert_eq!(after_resolving_tail("|\n*  Indexed 1 files\n|\n•  Done"), None);
    assert_eq!(after_resolving_tail("Resolving refs...\nLinking dynamic dispatch...\n"), None);
    assert_eq!(
        after_resolving_tail("Resolving refs...\nStoring...\nResolving refs...\n|\n*  Indexed 1 files\n|\n•  Done"),
        None
    );
}

fn after_resolving_tail(rest: &str) -> Option<&str> {
    let rest = &rest[rest.find("Resolving refs...\n")? + "Resolving refs...\n".len()..];
    let rest = rest.strip_prefix("Linking dynamic dispatch...\n")?;
    rest.strip_prefix("|\n*  Indexed 1 files\n|\n•  ")
}

mod integration {
    use super::after_resolving_tail;
    use super::super::run_init;
    use crate::index_support::IndexOptions;
    use ::cli_support::ASCII_GLYPHS;
    use ::cli_support::ServeEnv;
    use ::shared::test_support::TempDir;
    use ::store::location::create_directory;
    use ::store::location::database_path;
    use std::io::Cursor;

    #[test]
    fn zit_unsafe_refusal_precedes_creating_a_data_directory() {
        let tmp = TempDir::new("cli-init-home");
        let env = ServeEnv { home: Some(tmp.path.clone()), ..ServeEnv::default() };
        let mut out = Vec::new();
        assert_eq!(run_init(&tmp.path, &IndexOptions::default(), &env, &ASCII_GLYPHS,
            &mut Cursor::new(""), &mut out, &mut Vec::new()).unwrap(), 1);
        assert!(String::from_utf8(out).unwrap().contains("your home directory"));
        assert!(!database_path(&tmp.path).exists());
        assert!(create_directory(&tmp.path).is_ok());
    }

    #[test]
    fn zit_home_refusal_has_the_complete_ascii_clack_frame() {
        let tmp = TempDir::new("cli-init-home-frame");
        let env = ServeEnv { home: Some(tmp.path.clone()), ..ServeEnv::default() };
        let mut out = Vec::new();
        assert_eq!(run_init(&tmp.path, &IndexOptions::default(), &env, &ASCII_GLYPHS,
            &mut Cursor::new(""), &mut out, &mut Vec::new()).unwrap(), 1);
        assert_eq!(String::from_utf8(out).unwrap(), format!(concat!(
            "T  Initializing CodeGraph\n|\n",
            "x  Refusing to initialize in {} — it looks like your home directory.\n|\n",
            "•  Run this inside a specific project directory, or pass --force if you really mean to index everything under it.\n|\n",
            "—  \n\n"), tmp.path.display()));
    }

    #[cfg(unix)]
    #[test]
    fn rit_selected_target_init_through_a_symlinked_folder_gives_no_windows_notice() {
        // `.codegraph` links to `selected/` inside the project: that physical folder's different name is not
        // a WSL directory choice and must not trigger a Windows-drive notice.
        let tmp = TempDir::new("cli-init-symlink");
        // The fake home is a sibling folder: a home inside the project root would be refused as a parent of home.
        let home = TempDir::new("cli-init-symlink-home");
        let selected = tmp.join("selected");
        std::fs::create_dir_all(&selected).unwrap();
        std::os::unix::fs::symlink(&selected, tmp.join(".codegraph")).unwrap();
        std::fs::write(tmp.join("a.py"), "def alpha():\n    return 1\n").unwrap();
        let env = ServeEnv { home: Some(home.path.clone()), no_watchdog: Some("1".into()), ppid_poll: Some("0".into()), ..ServeEnv::default() };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = run_init(&tmp.path, &IndexOptions::default(), &env, &ASCII_GLYPHS,
            &mut Cursor::new(""), &mut out, &mut err);
        assert!(matches!(status, Ok(0)), "{status:?}");
        assert!(selected.join("tessera.db").is_file(), "the index was not written to the selected folder");
        let out = String::from_utf8(out).unwrap();
        assert!(!out.contains("is on a Windows drive"), "a Windows-drive notice was printed for a non-WSL symlink:\n{out}");
        assert!(out.starts_with("T  Initializing CodeGraph\n|\n*  Initialized in "), "{out}");
        let mut rest = out.as_str();
        let part = "\n|\nScanning files...\nParsing code...\n";
        let pos = rest.find(part).unwrap_or_else(|| panic!("missing {part:?} in {out}"));
        rest = &rest[pos + part.len()..];
        after_resolving_tail(rest).unwrap_or_else(|| panic!("missing the resolving tail in {out}"));
        assert!(out.ends_with("|\n—  Done\n\n"), "{out}");
    }
}
