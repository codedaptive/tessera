//! What a Pascal assignment's target says about a value given to it (the value of the fork's
//! pascalAssignmentTarget, tree-sitter.ts:10109-10112).

/// `Target`: the target's name or dotted name as resolution looks it up (`Callback`, `FEvents.OnGet`, a local as its
/// declared type `:TGet`). `Mode`: the name mode the target's declaration gives the value instead (`ref` for a local
/// declared with a routine type written out, `read` for one declared with a type no name stands for).
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PascalAssignedTo {
    Target(String),
    Mode(&'static str),
}
