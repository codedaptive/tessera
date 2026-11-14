//! The class and routine a Pascal name belongs to (the value of the fork's pascalScopeAt, tree-sitter.ts:9941).

/// The routine's class and lowercased name, and `text`: the index in `PascalWalkState::text_routines` of the header
/// the source text gives a broken tree's region, whose declarations the name also sees (the fork's `locals`), or
/// `None` for a routine the tree parsed.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct PascalNameScope {
    pub(crate) class_qn: Option<String>,
    pub(crate) routine: Option<String>,
    pub(crate) text: Option<usize>,
}
