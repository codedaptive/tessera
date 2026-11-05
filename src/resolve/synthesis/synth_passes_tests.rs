//! The ported registry row and its language gate (fork 4fdda779, callback-synthesizer.ts:5377-5381).

use std::collections::BTreeSet;

use super::synth_passes;
use crate::shared::Language;

#[test]
fn the_registry_is_a_static_slice_containing_only_iface_edges() {
    assert_eq!(synth_passes().len(), 1);
    assert_eq!(synth_passes()[0].name, "ifaceEdges");
    assert!(std::ptr::eq(synth_passes(), synth_passes()));
}

#[test]
fn every_fork_interface_language_enables_the_pass() {
    for language in [
        Language::Java,
        Language::Kotlin,
        Language::Csharp,
        Language::Swift,
        Language::Scala,
        Language::Go,
        Language::Rust,
        Language::Arkts,
        Language::Typescript,
        Language::Javascript,
        Language::Tsx,
        Language::Jsx,
    ] {
        assert!(
            (synth_passes()[0].gate)(&BTreeSet::from([language])),
            "{language}"
        );
    }
}

#[test]
fn the_gate_requires_at_least_one_interface_language() {
    let gate = synth_passes()[0].gate;
    assert!(!gate(&BTreeSet::new()));
    assert!(!gate(&BTreeSet::from([Language::Python])));
    assert!(gate(&BTreeSet::from([Language::Python, Language::Rust])));
}
