//! `PubPackage`: a pub package of the project.

/// A pub package (fork `PubPackage`, `dart-libraries.ts:341-344`): its pubspec.yaml's `name`, and the
/// project-relative directory holding that pubspec (empty for the project root).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PubPackage {
    pub(crate) name: String,
    pub(crate) root: String,
}
