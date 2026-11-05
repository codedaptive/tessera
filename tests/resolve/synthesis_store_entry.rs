//! Callback-edge synthesis, the registry step (U1): `synth_passes` (the fork's SYNTH_PASSES restricted to the one
//! ported row, ifaceEdges, callback-synthesizer.ts:5352 and 5377-5381 at 4fdda779) and `synthesize_store` end to end on
//! small Swift and Rust projects (`support::synth_index`): it stores exactly what `interface_override_edges` gives and
//! returns that count (5699-5719). No fork test covers these; they rest on the fork lines cited.

use std::collections::BTreeSet;

use tessera::resolve::synthesis::interface::interface_override_edges;
use tessera::resolve::synthesis::synth_passes;
use tessera::shared::{Edge, Language, Provenance};

use crate::support::synth_index::{metadata_json, SynthIndex};

/// Each edge as one comparable row: endpoints, kind, line, column, provenance, metadata text.
fn rows(edges: &[Edge]) -> Vec<String> {
    let mut out: Vec<String> = edges
        .iter()
        .map(|e| {
            format!(
                "{} {} -> {} @{:?}:{:?} {:?} {}",
                e.kind.as_str(),
                e.source,
                e.target,
                e.line,
                e.column,
                e.provenance,
                metadata_json(e)
            )
        })
        .collect();
    out.sort();
    out
}

// callback-synthesizer.ts:5377-5381 (4fdda779): the one ported row.
#[test]
fn the_registry_is_the_interface_pass_alone() {
    let names: Vec<&str> = synth_passes().iter().map(|p| p.name).collect();
    assert_eq!(names, vec!["ifaceEdges"]);
}

// callback-synthesizer.ts:5379 (4fdda779): java kotlin csharp swift scala go rust arkts and JS_FAMILY (:64).
#[test]
fn the_interface_pass_is_gated_on_its_languages() {
    let gate = synth_passes()[0].gate;
    assert!(gate(&BTreeSet::from([Language::Swift])));
    assert!(gate(&BTreeSet::from([Language::Rust])));
    assert!(!gate(&BTreeSet::from([Language::Python])));
    assert!(!gate(&BTreeSet::new()));
    for language in [
        Language::Java,
        Language::Kotlin,
        Language::Csharp,
        Language::Scala,
        Language::Go,
        Language::Arkts,
        Language::Typescript,
        Language::Javascript,
        Language::Tsx,
        Language::Jsx,
    ] {
        assert!(gate(&BTreeSet::from([language])), "{language}");
    }
}

const SWIFT: [(&str, &str); 2] = [
    (
        "Drawable.swift",
        "protocol Drawable {\n    func draw()\n}\n\nextension Drawable {\n    func draw() {}\n}\n",
    ),
    (
        "Circle.swift",
        "class Circle: Drawable {\n    func draw() {}\n}\n",
    ),
];

const RUST: (&str, &str) = (
    "src/lib.rs",
    "pub trait Source {\n    fn read(&mut self) -> usize;\n}\n\n\
pub struct FileSource { pub n: usize }\nimpl Source for FileSource {\n    fn read(&mut self) -> usize { self.n }\n}\n",
);

// callback-synthesizer.ts:5699-5719 (4fdda779): the merged edges are inserted and `merged.length` returned; with one
// pass and no manual mocks the merge is that pass's edges.
#[test]
fn synthesize_store_writes_what_the_interface_pass_gives_and_returns_the_count() {
    let index = SynthIndex::new(&[SWIFT[0], SWIFT[1], RUST], false);
    let expected = index.run(interface_override_edges);
    assert_eq!(expected.len(), 2);
    assert!(index.synthesized().is_empty());

    let count = index.synthesize();
    assert_eq!(count, expected.len());
    assert_eq!(rows(&index.synthesized()), rows(&expected));
}

/// Every stored synthesized edge: synthesizedBy interface-impl (callback-synthesizer.ts:1878), provenance heuristic
/// (:1877), and no `resolvedBy`, which only a resolved reference's edge carries.
fn assert_stored_edges_are_interface_impl(index: &SynthIndex) {
    index.synthesize();
    let stored = index.synthesized();
    assert!(!stored.is_empty());
    for e in &stored {
        let metadata = e.metadata.as_ref().expect("metadata");
        assert_eq!(metadata["synthesizedBy"], "interface-impl", "{e:?}");
        assert_eq!(e.provenance, Some(Provenance::Heuristic), "{e:?}");
        assert!(!metadata.contains_key("resolvedBy"), "{e:?}");
    }
}

#[test]
fn every_stored_synthesized_edge_of_swift_input_is_a_plain_interface_impl_edge() {
    assert_stored_edges_are_interface_impl(&SynthIndex::new(&SWIFT, false));
}

#[test]
fn every_stored_synthesized_edge_of_rust_input_is_a_plain_interface_impl_edge() {
    assert_stored_edges_are_interface_impl(&SynthIndex::new(&[RUST], false));
}
