//! One call's argument side effects (SPEC rule 64, reason 5): which arguments a call site passes have side effects.

mod arg_side_effects;
mod arg_side_effects_answer;
mod call_position;
mod expression_form;
mod find_call;
mod python_expression_form;
mod rust_expression_form;
mod side_effect_free;
pub use arg_side_effects::arg_side_effects;
pub use arg_side_effects_answer::ArgSideEffectsAnswer;
pub use call_position::CallPosition;
#[cfg(test)]
mod arg_side_effects_tests;
#[cfg(test)]
mod find_call_tests;
#[cfg(test)]
mod python_expression_form_tests;
#[cfg(test)]
mod rust_expression_form_tests;
#[cfg(test)]
mod side_effect_free_tests;
