use super::super::gather::ExploreGather;
use super::super::rendering::explore_render_fixture_tests::gather;
use super::compute_explore_file_mass::compute_explore_file_mass;
use super::ExploreFileGroup;
use ::shared::Language;
use ::shared::NodeKind;
use crate::explore::diagnostics::ExploreCandidateMeta;
use ::tool_support::project::test_project::node;
use std::collections::HashSet;

/// A gather whose subgraph holds one function per `(id, path)` and whose roots are `roots`.
fn graph_of(nodes: &[(&str, &str)], roots: &[&str]) -> ExploreGather {
    let mut g = gather();
    for &(id, path) in nodes {
        g.subgraph
            .insert(node(id, NodeKind::Function, path, Language::Typescript));
    }
    g.subgraph.roots = roots.iter().map(|r| r.to_string()).collect();
    g
}

fn group(path: &str, penalty: f64, ambient: bool) -> ExploreFileGroup {
    ExploreFileGroup {
        path: path.into(),
        nodes: Vec::new(),
        meta: ExploreCandidateMeta {
            penalty,
            ambient_declaration: ambient,
            ..Default::default()
        },
    }
}

#[test]
fn a_seed_carries_all_the_mass_of_its_file_and_the_maximum_is_the_largest_file() {
    let g = graph_of(&[("a", "src/a.ts"), ("b", "src/b.ts")], &["a"]);
    let (entries, masses, max_graph) = compute_explore_file_mass(&g, &[]);
    assert_eq!(entries, HashSet::from(["a".to_string()]));
    assert_eq!(masses["src/a.ts"], 1.0);
    assert_eq!(masses["src/b.ts"], 0.0);
    assert_eq!(max_graph, 1.0);
}

#[test]
fn a_penalty_scales_its_own_file_before_the_maximum_is_taken() {
    let g = graph_of(&[("a", "src/a.ts"), ("b", "src/b.ts")], &["a"]);
    let (_, masses, max_graph) = compute_explore_file_mass(&g, &[group("src/a.ts", 0.5, false)]);
    assert_eq!(masses["src/a.ts"], 0.5);
    assert_eq!(max_graph, 0.5);
}

#[test]
fn an_ambient_declaration_seed_is_damped_unless_it_is_the_only_seed() {
    let g = graph_of(&[("a", "src/a.ts"), ("t", "src/types.d.ts")], &["a", "t"]);
    let all = [group("src/types.d.ts", 1.0, true)];
    let (_, masses, max_graph) = compute_explore_file_mass(&g, &all);
    assert_eq!(masses["src/a.ts"], 1.0);
    assert_eq!(masses["src/types.d.ts"], 0.0);
    assert_eq!(max_graph, 1.0);

    let only = graph_of(&[("t", "src/types.d.ts")], &["t"]);
    let (_, masses, _) = compute_explore_file_mass(&only, &all);
    assert_eq!(masses["src/types.d.ts"], 1.0);
}

#[test]
fn the_first_element_is_the_roots_and_named_ids_even_without_nodes() {
    let mut g = graph_of(&[], &["a"]);
    g.named_ids.insert("b".into());
    let (entries, masses, max_graph) = compute_explore_file_mass(&g, &[]);
    assert_eq!(entries, HashSet::from(["a".to_string(), "b".to_string()]));
    assert!(masses.is_empty());
    assert_eq!(max_graph, 0.0);
}
