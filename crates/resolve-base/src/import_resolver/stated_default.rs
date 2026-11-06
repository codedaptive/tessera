//! `StatedDefault`: what an `export default` statement exports.

use crate::shared::Node;

/// What a file's `export default` statement exports.
#[derive(Debug, Clone, PartialEq)]
pub enum StatedDefault {
    /// The node it declares or names.
    Node(Node),
    /// A function or class with no name: no node stands for it.
    Anonymous,
    /// Nothing a node answers: an expression, a binding the file does not declare, no statement, or a non-JS file.
    Unstated,
}
