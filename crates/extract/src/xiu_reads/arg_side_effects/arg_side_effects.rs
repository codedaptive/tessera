//! `arg_side_effects`: which arguments of one Rust or Python call have side effects (SPEC rule 64, reason 5).

use super::expression_form::ExpressionForm;
use super::find_call::find_call;
use super::python_expression_form::python_expression_form;
use super::rust_expression_form::rust_expression_form;
use super::side_effect_free::side_effect_free;
use super::{ArgSideEffectsAnswer, CallPosition};
use crate::xiu_reads::xiu_tree::xiu_tree;
use ::shared::Language;

/// For the call in `content` whose called name spans `call`, one flag per argument, `true` when it has side
/// effects by SPEC rule 64(5); `NoCall` when no call's name spans `call`, `Unsupported` for a language other than
/// Rust or Python. Comments and Rust attributes in the argument list are not arguments; a Python call whose
/// argument is a bare generator expression has that one argument.
pub fn arg_side_effects(content: &str, language: Language, call: CallPosition) -> ArgSideEffectsAnswer {
    let (call_kind, form): (&str, fn(&str) -> ExpressionForm) = match language {
        Language::Rust => ("call_expression", rust_expression_form),
        Language::Python => ("call", python_expression_form),
        _ => return ArgSideEffectsAnswer::Unsupported,
    };
    let Some(tree) = xiu_tree(content, language) else {
        return ArgSideEffectsAnswer::Unsupported;
    };
    let Some(found) = find_call(&tree, content, call_kind, call) else {
        return ArgSideEffectsAnswer::NoCall;
    };
    let Some(arguments) = found.child_by_field_name("arguments") else {
        return ArgSideEffectsAnswer::Args(Vec::new());
    };
    if arguments.kind() == "generator_expression" {
        return ArgSideEffectsAnswer::Args(vec![!side_effect_free(arguments, form)]);
    }
    let flags = arguments
        .named_children(&mut arguments.walk())
        .filter(|argument| !argument.is_extra() && argument.kind() != "attribute_item")
        .map(|argument| !side_effect_free(argument, form))
        .collect();
    ArgSideEffectsAnswer::Args(flags)
}
