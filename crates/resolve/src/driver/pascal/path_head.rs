//! `PathHead`: what the first link of a dotted Pascal name is.

use ::shared::Node;

/// A value of a known class (`type_node`), the class itself (`class_ref`), or a unit's file (`unit_file`); a value
/// whose class the project does not declare has neither (the fork's `{type, classRef, unitFile}`,
/// pascal-scope.ts:577).
#[derive(Debug, Clone, PartialEq)]
pub(super) struct PathHead {
    pub(super) type_node: Option<Node>,
    pub(super) class_ref: bool,
    pub(super) unit_file: Option<String>,
}
