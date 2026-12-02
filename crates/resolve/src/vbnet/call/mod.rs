//! VB.NET calls through a typed receiver: the type's method, an indexed member, or an extension method (fork
//! vbnet-receivers.ts).

mod match_vb_path_call;
mod match_vb_typed_call;
mod vb_call_on_value;
mod vb_extension_for;
pub(crate) use match_vb_path_call::match_vb_path_call;
pub(crate) use match_vb_typed_call::match_vb_typed_call;
pub(crate) use vb_call_on_value::vb_call_on_value;
pub(crate) use vb_extension_for::vb_extension_for;
#[cfg(test)]
mod match_vb_path_call_tests;
#[cfg(test)]
mod match_vb_typed_call_tests;
#[cfg(test)]
mod vb_call_on_value_tests;
#[cfg(test)]
mod vb_extension_for_tests;
