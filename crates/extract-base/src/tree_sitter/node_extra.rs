//! Hook-provided fields for a node created by the common context.

use crate::shared::Visibility;

#[derive(Default)]
pub(crate) struct NodeExtra {
    pub qualified_name: Option<String>,
    pub docstring: Option<String>,
    pub signature: Option<String>,
    pub visibility: Option<Visibility>,
    pub is_exported: Option<bool>,
    pub is_async: Option<bool>,
    pub is_static: Option<bool>,
    pub is_abstract: Option<bool>,
    pub decorators: Option<Vec<String>>,
    pub type_parameters: Option<Vec<String>>,
    pub return_type: Option<String>,
}
