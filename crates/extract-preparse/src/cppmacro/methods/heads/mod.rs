//! Reading the method definitions a macro's expansion writes (the fork's `cppDefinitionHeads` and the helpers it
//! and the node minting use, `normalizeCppReturnType` and `stripCppTemplateArgs` from `languages/c-cpp.ts` among
//! them).

mod body_open_after;
mod cpp_definition_head;
mod cpp_definition_heads;
mod cpp_type_text;
mod normalize_cpp_return_type;
mod qualified_callable_at;
mod strip_cpp_template_args;

pub(crate) use body_open_after::body_open_after;
pub(crate) use cpp_definition_head::CppDefinitionHead;
pub(crate) use cpp_definition_heads::cpp_definition_heads;
pub(crate) use cpp_type_text::cpp_type_text;
pub(crate) use normalize_cpp_return_type::normalize_cpp_return_type;
pub(crate) use qualified_callable_at::qualified_callable_at;
pub(crate) use strip_cpp_template_args::strip_cpp_template_args;

#[cfg(test)]
mod body_open_after_tests;
#[cfg(test)]
mod cpp_definition_head_tests;
#[cfg(test)]
mod cpp_definition_heads_tests;
#[cfg(test)]
mod cpp_type_text_tests;
#[cfg(test)]
mod normalize_cpp_return_type_tests;
#[cfg(test)]
mod qualified_callable_at_tests;
#[cfg(test)]
mod strip_cpp_template_args_tests;
