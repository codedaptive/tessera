//! `ConditionalGroup`: pascal-preparse.ts:437-440.

/// A conditional compiler directive group, from its `{$IF…}`, `{$IFDEF…}`, `{$IFNDEF…}` or `{$IFOPT…}` to its
/// `{$ENDIF}` or `{$IFEND}`. `bounds` holds the `[start, end)` offsets of the group's own directives in order, its
/// `{$ELSE}`s and `{$ELSEIF…}`s between, so branch `b` runs from `bounds[2b + 1]` to `bounds[2b + 2]`; `nested[b]`
/// says whether another group sits in that branch.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ConditionalGroup {
    pub(crate) bounds: Vec<usize>,
    pub(crate) nested: Vec<bool>,
}
