//! Each side's substitutions: the run's paths for both, the R-1 mappings for Tessera's alone, after the paths.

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
