//! Ported registry order and language gates (4fdda779 callback-synthesizer.ts:5368,5378-5382,5396-5399).

use std::collections::BTreeSet;
use super::synth_passes;
use ::shared::Language;

#[test]
fn registry_has_three_passes_in_merge_order() {
    // 4fdda779 callback-synthesizer.ts:5368,5378-5382,5396-5399
    assert_eq!(synth_passes().iter().map(|p| p.name).collect::<Vec<_>>(), ["jsxEdges", "ifaceEdges", "mybatisEdges"]);
    assert!(std::ptr::eq(synth_passes(), synth_passes()));
}

#[test]
fn interface_gate_keeps_all_fork_languages() {
    // 4fdda779 callback-synthesizer.ts:5378-5382
    let gate = synth_passes().iter().find(|p| p.name == "ifaceEdges").unwrap().gate;
    for language in [Language::Java, Language::Kotlin, Language::Csharp, Language::Swift, Language::Scala,
        Language::Go, Language::Rust, Language::Arkts, Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx] {
        assert!(gate(&BTreeSet::from([language])), "{language}");
    }
    assert!(!gate(&BTreeSet::new()));
    assert!(!gate(&BTreeSet::from([Language::Python])));
    assert!(gate(&BTreeSet::from([Language::Python, Language::Rust])));
}

#[test]
fn jsx_gate_accepts_only_js_family() {
    // 4fdda779 callback-synthesizer.ts:5368
    let gate = synth_passes().iter().find(|p| p.name == "jsxEdges").unwrap().gate;
    for language in [Language::Typescript, Language::Javascript, Language::Tsx, Language::Jsx] {
        assert!(gate(&BTreeSet::from([language])), "{language}");
    }
    for language in [Language::Python, Language::Java] {
        assert!(!gate(&BTreeSet::from([language])), "{language}");
    }
}

#[test]
fn mybatis_gate_requires_jvm_mapper_and_xml() {
    // 4fdda779 callback-synthesizer.ts:5396-5399
    let gate = synth_passes().iter().find(|p| p.name == "mybatisEdges").unwrap().gate;
    for languages in [vec![Language::Java, Language::Xml], vec![Language::Kotlin, Language::Xml]] {
        assert!(gate(&languages.into_iter().collect()));
    }
    for languages in [vec![Language::Xml], vec![Language::Java], vec![Language::Kotlin], vec![Language::Python, Language::Xml]] {
        assert!(!gate(&languages.into_iter().collect()));
    }
}
