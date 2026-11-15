//! The Dart walker configuration, fork 4fdda779 languages/dart.ts:519-837 (`dartExtractor`). Stateless; each file
//! gets its own walker context.

/// Dart's tree-sitter walker: its grammar mappings, hooks and metadata are in dart_language.rs, dart_hooks.rs and
/// dart_metadata.rs.
#[derive(Default)]
pub struct DartExtractor;
