use std::path::PathBuf;

use super::{parse_kit_repos, KitRepo};

fn fields(repo: &KitRepo) -> (&str, &str, PathBuf) {
    (repo.name.as_str(), repo.release.as_str(), repo.path.clone())
}

#[test]
fn an_empty_record_has_no_entries() {
    assert!(parse_kit_repos("").is_empty());
}

#[test]
fn one_entry_is_its_name_release_and_path() {
    let parsed = parse_kit_repos("mootkit|v1.4.2|/Users/bob/devlop/mootkit");
    assert_eq!(parsed.len(), 1);
    let repo = parsed[0].as_ref().ok().expect("parsed");
    assert_eq!(fields(repo), ("mootkit", "v1.4.2", PathBuf::from("/Users/bob/devlop/mootkit")));
}

#[test]
fn several_entries_parse_in_order() {
    let parsed = parse_kit_repos("a|v1.0.0|/r/a;b|v2.3.4|/r/b;c|unknown|/r/c");
    let repos: Vec<(&str, &str, PathBuf)> = parsed.iter().map(|r| fields(r.as_ref().ok().expect("parsed"))).collect();
    assert_eq!(
        repos,
        [
            ("a", "v1.0.0", PathBuf::from("/r/a")),
            ("b", "v2.3.4", PathBuf::from("/r/b")),
            ("c", "unknown", PathBuf::from("/r/c")),
        ]
    );
}

#[test]
fn a_bad_entry_is_an_error_naming_it_while_the_others_parse() {
    for bad in ["broken", "x|v1.0.0", "x|v1.0.0|/r/x|extra", "|v1.0.0|/r/x", "x||/r/x", "x|v1.0.0|"] {
        let parsed = parse_kit_repos(&format!("a|v1.0.0|/r/a;{bad};b|v2.0.0|/r/b"));
        assert_eq!(parsed.len(), 3, "{bad}");
        assert_eq!(parsed[0].as_ref().ok().map(fields), Some(("a", "v1.0.0", PathBuf::from("/r/a"))), "{bad}");
        let error = parsed[1].as_ref().err().expect("a bad entry is an error");
        assert!(error.contains(bad), "{error:?} names {bad:?}");
        assert_eq!(parsed[2].as_ref().ok().map(fields), Some(("b", "v2.0.0", PathBuf::from("/r/b"))), "{bad}");
    }
}
