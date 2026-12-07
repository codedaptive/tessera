//! VB.NET declared types as the source writes them, and what a statement binds a name to (fork vbnet-receivers.ts).

mod is_vb_builtin;
mod read_vb_type;
mod split_vb_args;
mod vb_binding;
mod vb_binding_on;
mod vb_binding_patterns;
mod vb_builtin_keyword;
mod vb_close_paren;
mod vb_element_type;
mod vb_patterns;
mod vb_sited;
mod vb_substitute;
mod vb_type;
mod vb_type_key;
mod vb_value_binding;
pub(crate) use is_vb_builtin::is_vb_builtin;
pub(crate) use read_vb_type::read_vb_type;
pub(crate) use split_vb_args::split_vb_args;
pub(crate) use vb_binding::VbBinding;
pub(crate) use vb_binding_on::vb_binding_on;
pub(crate) use vb_builtin_keyword::vb_builtin_keyword;
pub(crate) use vb_close_paren::vb_close_paren;
pub(crate) use vb_element_type::vb_element_type;
pub(crate) use vb_sited::vb_sited;
pub(crate) use vb_substitute::vb_substitute;
pub(crate) use vb_type::VbType;
pub(crate) use vb_type_key::vb_type_key;
pub(crate) use vb_value_binding::vb_value_binding;
#[cfg(test)]
mod is_vb_builtin_tests;
#[cfg(test)]
mod read_vb_type_tests;
#[cfg(test)]
mod split_vb_args_tests;
#[cfg(test)]
mod vb_binding_on_tests;
#[cfg(test)]
mod vb_binding_patterns_tests;
#[cfg(test)]
mod vb_builtin_keyword_tests;
#[cfg(test)]
mod vb_close_paren_tests;
#[cfg(test)]
mod vb_element_type_tests;
#[cfg(test)]
mod vb_sited_tests;
#[cfg(test)]
mod vb_substitute_tests;
#[cfg(test)]
mod vb_type_key_tests;
#[cfg(test)]
mod vb_value_binding_tests;
