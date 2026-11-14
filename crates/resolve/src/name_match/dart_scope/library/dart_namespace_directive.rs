//! `DartNamespaceDirective`: one `import` or `export` directive.

use super::name_filter::NameFilter;

/// An `import` or `export` directive (fork `DartNamespaceDirective`, `dart-libraries.ts:60-66`).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct DartNamespaceDirective {
    /// The URI, then each conditional alternative (`if (dart.library.io) 'io.dart'`).
    pub(crate) uris: Vec<String>,
    /// The `p` of `import '…' as p`.
    pub(crate) prefix: Option<String>,
    /// What its `show` / `hide` combinators let through.
    pub(crate) filter: NameFilter,
}
