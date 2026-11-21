//! `MacroWalkDefinition`: what the walk knows of one macro name.

/// Whether the name is defined, its value read as a condition (known only after a certain `#define`), and whether it
/// is a function-like macro that does not wrap a same-named function (fork cpp-macro-visibility.ts:293). A name no
/// directive has touched is all unknown, the default: the build may set it on the command line.
#[derive(Clone, Copy, Default, PartialEq)]
pub(super) struct MacroWalkDefinition {
    pub(super) defined: Option<bool>,
    pub(super) value: Option<bool>,
    pub(super) is_macro: Option<bool>,
}
