//! `language_family`: the languages that share a type system or runtime (the fork's `LANGUAGE_FAMILY`).

use ::shared::Language;

/// The family of a language that shares one with others (a Kotlin `Foo.BAR` can name a Java `Foo`); `None` for a
/// language that is its own family.
pub(crate) fn language_family(language: Language) -> Option<&'static str> {
    use ::shared::language::Language::*;
    match language {
        Java | Kotlin | Scala => Some("jvm"),
        Swift | Objc | C | Cpp => Some("native"),
        Typescript | Tsx | Javascript | Jsx | Arkts | Svelte | Vue | Astro => Some("web"),
        Csharp | Razor | Vbnet => Some("dotnet"),
        Cfml | Cfscript => Some("cfml"),
        _ => None,
    }
}
