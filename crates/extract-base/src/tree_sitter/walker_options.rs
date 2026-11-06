//! Non-AST configuration of the shared dispatcher.

use crate::shared::NodeKind;

#[derive(Default)]
pub(crate) struct WalkerOptions {
    pub methods_are_top_level: bool,
    pub skip_bodiless_class: bool,
    pub allow_bodiless_struct: bool,
    pub interface_kind: Option<NodeKind>,
    pub extra_class_types: &'static [&'static str],
    pub docstring_step_over: &'static [&'static str],
    pub signature_as_written: bool,
    pub docstring_skips_trailing_comments: bool,
    pub docstring_skips_detached_comments: bool,
    pub docstring_skips_directives: bool,
    pub decorator_step_over: &'static [&'static str],
}
