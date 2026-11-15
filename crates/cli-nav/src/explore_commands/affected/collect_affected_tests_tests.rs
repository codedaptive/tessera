use super::collect_affected_tests::collect_affected_tests;

fn graph(file: &str) -> Vec<String> {
    let paths: &[&str] = match file {
        "src" => &["mid", "z.test"],
        "mid" => &["src", "a.test", "deep"],
        "deep" => &["a.test", "last.test"],
        "z.test" => &["unreachable.test"],
        _ => &[],
    };
    paths.iter().map(|s| (*s).into()).collect()
}

#[test]
fn zut_transitive_bfs_sorts_and_counts_unique_dependents_even_with_cycles() {
    let result = collect_affected_tests(&["src".into()], f64::NAN, &|p| p.ends_with(".test"), &mut graph);
    assert_eq!(result, (vec!["a.test".into(), "last.test".into(), "z.test".into()], 5));
}

#[test]
fn zut_depth_zero_does_not_visit_dependents() {
    assert_eq!(collect_affected_tests(&["src".into()], 0.0, &|p| p.ends_with(".test"), &mut graph), (vec![], 0));
}

#[test]
fn zut_depth_one_visits_direct_dependents_only() {
    assert_eq!(collect_affected_tests(&["src".into()], 1.0, &|p| p.ends_with(".test"), &mut graph), (vec!["z.test".into()], 2));
}

#[test]
fn zut_changed_test_is_listed_without_traversing_it() {
    let mut calls = Vec::new();
    let result = collect_affected_tests(&["z.test".into()], f64::NAN, &|p| p.ends_with(".test"), &mut |p| { calls.push(p.to_string()); graph(p) });
    assert_eq!(result, (vec!["z.test".into()], 0));
    assert!(calls.is_empty());
}

#[test]
fn zut_dependents_are_counted_once_across_changed_files() {
    let result = collect_affected_tests(&["src".into(), "mid".into()], f64::NAN, &|p| p.ends_with(".test"), &mut graph);
    assert_eq!(result, (vec!["a.test".into(), "last.test".into(), "z.test".into()], 6));
}
