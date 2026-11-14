//! `FunctionParts`: what `function_parts` answers (4fdda779 frameworks/react.ts:1649). Named
//! `function_parts_type.rs` because `function_parts.rs` holds the function of the same name.

/// A function's parameter list's inside and its body: a block's inside when `block`, else the expression.
#[derive(Debug, PartialEq)]
pub(super) struct FunctionParts<'a> {
    pub(super) params: &'a str,
    pub(super) body: &'a str,
    pub(super) block: bool,
}
