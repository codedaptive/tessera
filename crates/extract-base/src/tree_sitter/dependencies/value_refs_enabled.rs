//! Same-file value references use the pinned language gate and opt-out switch.

use ::shared::Language;

pub(crate) fn value_refs_enabled(language: Language) -> bool {
    use ::shared::language::Language::*;
    matches!(
        language,
        Typescript
            | Javascript
            | Tsx
            | Jsx
            | Arkts
            | Go
            | Python
            | Rust
            | Ruby
            | C
            | Java
            | Csharp
            | Php
            | Scala
            | Kotlin
            | Swift
            | Dart
            | Pascal
    ) && std::env::var_os("CODEGRAPH_VALUE_REFS").is_none_or(|value| value != "0")
}
