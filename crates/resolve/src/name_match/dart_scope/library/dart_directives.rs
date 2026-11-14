//! `DartDirectives`: the directives at the head of a Dart file.

use super::dart_namespace_directive::DartNamespaceDirective;
use super::dart_part_of::DartPartOf;

/// The `library`, `part`, `part of`, `import` and `export` directives at the head of a Dart file (fork
/// `DartDirectives`, `dart-libraries.ts:69-76`).
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct DartDirectives {
    /// `library a.b;` gives `a.b`, `library;` gives an empty name, no directive `None`.
    pub(crate) library_name: Option<String>,
    pub(crate) part_of: Option<DartPartOf>,
    /// The URIs of its `part` directives.
    pub(crate) parts: Vec<String>,
    pub(crate) imports: Vec<DartNamespaceDirective>,
    pub(crate) exports: Vec<DartNamespaceDirective>,
}
