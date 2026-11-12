//! Each side's substitutions: the run's paths for both, the R-1 mappings for Tessera's alone, after the paths.

use crate::normalise_text::normalise_text;
use crate::side_substitutions::side_substitutions;

const SUBST: &str = "<RUN>\t/w/run\n";

#[test]
fn the_forks_side_gets_the_paths_alone() {
    assert_eq!(
        side_substitutions(SUBST, "fork").unwrap(),
        vec![("/w/run".to_string(), "<RUN>".to_string())]
    );
}

#[test]
fn tesseras_side_gets_the_r1_mappings_after_the_paths() {
    let subs = side_substitutions(SUBST, "tessera").unwrap();
    assert_eq!(subs[0], ("/w/run".to_string(), "<RUN>".to_string()));
    assert!(subs[1..].contains(&("tessera.db".to_string(), "codegraph.db".to_string())));
    assert!(subs[1..].contains(&("tessera ".to_string(), "codegraph ".to_string())));
}

#[test]
fn tesseras_backend_is_normalised_but_other_status_lines_are_unchanged() {
    let subs = side_substitutions(SUBST, "tessera").unwrap();
    let pair = (
        "**Backend:** PersistenceKit (SQLite) — full WAL + search sidecar".to_string(),
        "**Backend:** node:sqlite (Node built-in) — full WAL + FTS5".to_string(),
    );
    assert!(!side_substitutions(SUBST, "fork").unwrap().contains(&pair));
    assert!(subs.contains(&pair));
    assert_eq!(
        normalise_text(
            "**Backend:** PersistenceKit (SQLite) — full WAL + search sidecar\n**Total nodes:** 71689\n**Journal mode:** wal (concurrent reads safe)\n",
            &subs,
        ),
        "**Backend:** node:sqlite (Node built-in) — full WAL + FTS5\n**Total nodes:** 71689\n**Journal mode:** wal (concurrent reads safe)\n"
    );
}
