//! What a VB.NET name is bound to where it is read, and what a member's declaration says (fork vbnet-receivers.ts).

mod is_vb_shared_member;
mod vb_bcl_instance_methods;
mod vb_code_window;
mod vb_declared_return_type;
mod vb_extension;
mod vb_extension_of;
mod vb_local_binding;
mod vb_may_extend;
mod vb_member_declared_type;
mod vb_names_without_running;
mod vb_scope_start_line;
mod vb_takes_no_arguments;
pub(crate) use is_vb_shared_member::is_vb_shared_member;
pub(crate) use vb_bcl_instance_methods::vb_bcl_instance_methods;
pub(crate) use vb_declared_return_type::vb_declared_return_type;
pub(crate) use vb_extension::VbExtension;
pub(crate) use vb_extension_of::vb_extension_of;
pub(crate) use vb_local_binding::vb_local_binding;
pub(crate) use vb_may_extend::vb_may_extend;
pub(crate) use vb_member_declared_type::vb_member_declared_type;
pub(crate) use vb_names_without_running::vb_names_without_running;
pub(crate) use vb_scope_start_line::vb_scope_start_line;
pub(crate) use vb_takes_no_arguments::vb_takes_no_arguments;
#[cfg(test)]
mod is_vb_shared_member_tests;
#[cfg(test)]
mod vb_bcl_instance_methods_tests;
#[cfg(test)]
mod vb_code_window_tests;
#[cfg(test)]
mod vb_declared_return_type_tests;
#[cfg(test)]
mod vb_extension_of_tests;
#[cfg(test)]
mod vb_local_binding_tests;
#[cfg(test)]
mod vb_may_extend_tests;
#[cfg(test)]
mod vb_member_declared_type_tests;
#[cfg(test)]
mod vb_names_without_running_tests;
#[cfg(test)]
mod vb_scope_start_line_tests;
#[cfg(test)]
mod vb_takes_no_arguments_tests;
