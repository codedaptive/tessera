use super::exact_name_confidence::exact_name_confidence;
use ::resolve_base::{context::MemoryContext, test_support::{node, uref}};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn func(id: &str, qn: &str, file: &str) -> Node {
    node(id, NodeKind::Function, "run", qn, file, Language::Typescript, 1)
}

fn weigh(best: usize, candidates: &[Node], file: &str) -> f64 {
    let r = uref("caller", "run", EdgeKind::Calls.into(), file, Language::Typescript, 5);
    let refs: Vec<&Node> = candidates.iter().collect();
    exact_name_confidence(refs[best], &r, &refs, &MemoryContext::default())
}

// Fork name-matcher.ts:14753-14760.
#[test]
fn zut_decisive_same_file_match() {
    let candidates = [func("own", "run", "src/app.ts"), func("other", "lib::run", "lib/lib.ts")];
    assert_eq!(weigh(0, &candidates, "src/app.ts"), 0.9);
}

#[test]
fn zut_uniquely_closest_copy() {
    let candidates = [func("near", "util::run", "lib/a/util.ts"), func("far", "util::run", "vendor/b/util.ts")];
    assert_eq!(weigh(0, &candidates, "lib/a/main.ts"), 0.8);
}

#[test]
fn zut_near_directory() {
    let candidates = [func("near", "x::run", "a/b/x.ts"), func("far", "y::run", "z/y.ts")];
    assert_eq!(weigh(0, &candidates, "a/b/main.ts"), 0.7);
}

#[test]
fn zut_far_directory() {
    let candidates = [func("near", "x::run", "a/b/x.ts"), func("far", "y::run", "z/y.ts")];
    assert_eq!(weigh(1, &candidates, "a/b/main.ts"), 0.4);
}
