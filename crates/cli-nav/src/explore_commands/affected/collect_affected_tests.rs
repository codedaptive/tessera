//! `collect_affected_tests`: the breadth-first walk from changed files to the test files that depend on them
//! (`codegraph.ts:3084-3116` at `4fdda779`).

use std::collections::{BTreeSet, HashSet, VecDeque};

/// The test files reached from `changed` through `dependents`, sorted, and the number of distinct dependents
/// met. A changed file `is_test` accepts is listed itself and not walked. Each other changed file is walked
/// breadth-first with its own visited set; a dependent test is listed and not walked further, any other
/// dependent is queued one level deeper. A file at depth `max_depth` or more is not expanded; a NaN
/// `max_depth` never compares as reached, so the walk is unbounded.
pub(super) fn collect_affected_tests(
    changed: &[String],
    max_depth: f64,
    is_test: &dyn Fn(&str) -> bool,
    dependents: &mut dyn FnMut(&str) -> Vec<String>,
) -> (Vec<String>, usize) {
    let mut affected = BTreeSet::new();
    let mut all_dependents = HashSet::new();
    for file in changed {
        if is_test(file) {
            affected.insert(file.clone());
            continue;
        }
        let mut queue = VecDeque::from([(file.clone(), 0u32)]);
        let mut visited = HashSet::from([file.clone()]);
        while let Some((current, depth)) = queue.pop_front() {
            if f64::from(depth) >= max_depth {
                continue;
            }
            for dependent in dependents(&current) {
                if !visited.insert(dependent.clone()) {
                    continue;
                }
                all_dependents.insert(dependent.clone());
                if is_test(&dependent) {
                    affected.insert(dependent);
                } else {
                    queue.push_back((dependent, depth + 1));
                }
            }
        }
    }
    (affected.into_iter().collect(), all_dependents.len())
}
