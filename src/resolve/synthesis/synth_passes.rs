//! The fork's SYNTH_PASSES restricted to ported rows, in merge order (4fdda779:5352-5381).
//! The other synthesis rows belong to later requests (4fdda779, callback-synthesizer.ts:SYNTH_PASSES).

use super::interface::interface_override_edges;
use super::SynthPass;
use crate::shared::Language;

/// The ported registry rows and their fork language gates (4fdda779, callback-synthesizer.ts:5377-5381).
pub fn synth_passes() -> &'static [SynthPass] {
    static PASSES: [SynthPass; 1] = [SynthPass {
        name: "ifaceEdges",
        gate: |languages| {
            languages.iter().any(|language| {
                matches!(
                    language,
                    Language::Java
                        | Language::Kotlin
                        | Language::Csharp
                        | Language::Swift
                        | Language::Scala
                        | Language::Go
                        | Language::Rust
                        | Language::Arkts
                        | Language::Typescript
                        | Language::Javascript
                        | Language::Tsx
                        | Language::Jsx
                )
            })
        },
        run: interface_override_edges,
    }];
    &PASSES
}
