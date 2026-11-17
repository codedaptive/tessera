use super::merge_chunk_outs::merge_chunk_outs;
use super::ChunkOut;
use ::resolve_base::types::UnresolvedRef;
use ::shared::{Edge, EdgeKind, Language};

fn failure(name: &str) -> UnresolvedRef {
    UnresolvedRef {
        from_node_id: "caller".into(), reference_name: name.into(),
        reference_kind: EdgeKind::Calls.into(), line: 1, column: 1,
        file_path: "a.rs".into(), language: Language::Rust, candidates: None,
        row_id: None, name_tail: None,
    }
}

fn edge(target: &str) -> Edge {
    Edge {
        source: "caller".into(), target: target.into(), kind: EdgeKind::Calls,
        metadata: None, line: None, column: None, provenance: None,
    }
}

fn out(name: &str, methods: &[(&str, usize)]) -> ChunkOut {
    let mut out = ChunkOut::default();
    out.result.unresolved.push(failure(name));
    out.result.stats.total = 1;
    out.result.stats.unresolved = 1;
    for (method, count) in methods {
        out.result.stats.by_method.insert((*method).into(), *count);
    }
    out.edges.push(edge(&format!("{name}-edge")));
    out.type_member_edges.push(edge(&format!("{name}-member")));
    out
}

#[test]
fn outputs_concatenate_in_the_order_given_and_counts_add_key_by_key() {
    let merged = merge_chunk_outs([out("first", &[("a", 1)]), out("second", &[("a", 2), ("b", 1)])]);
    let names: Vec<&str> = merged.result.unresolved.iter().map(|r| r.reference_name.as_str()).collect();
    assert_eq!(names, ["first", "second"]);
    let targets: Vec<&str> = merged.edges.iter().map(|e| e.target.as_str()).collect();
    assert_eq!(targets, ["first-edge", "second-edge"]);
    let members: Vec<&str> = merged.type_member_edges.iter().map(|e| e.target.as_str()).collect();
    assert_eq!(members, ["first-member", "second-member"]);
    assert_eq!(merged.result.stats.total, 2);
    assert_eq!(merged.result.stats.unresolved, 2);
    assert_eq!(merged.result.stats.by_method.get("a"), Some(&3));
    assert_eq!(merged.result.stats.by_method.get("b"), Some(&1));
}

#[test]
fn no_outputs_merge_to_an_empty_one() {
    assert_eq!(merge_chunk_outs([]), ChunkOut::default());
}
