//! VB.NET resolution: a member read through a project type's name (`Win32.SWP_NOSIZE`), linked to the member and to
//! the type (fork 4fdda779 vbnet-receivers.ts, the through-type branch of `matchVbMemberRead`).

mod is_vb_module;
mod is_vb_module_member;
mod is_vb_value_bound;
mod match_vb_type_member_read;
mod parse_vb_type_member_read;
mod read_through;
mod vb_own_member;
mod vb_type_owners;
mod vb_value_kinds;
pub(crate) use is_vb_module::is_vb_module;
pub(crate) use is_vb_module_member::is_vb_module_member;
pub(crate) use is_vb_value_bound::is_vb_value_bound;
pub(crate) use match_vb_type_member_read::match_vb_type_member_read;
pub(crate) use parse_vb_type_member_read::parse_vb_type_member_read;
pub(crate) use read_through::read_through;
pub(crate) use vb_own_member::vb_own_member;
pub(crate) use vb_type_owners::vb_type_owners;
pub(crate) use vb_value_kinds::VB_VALUE_KINDS;
#[cfg(test)]
mod is_vb_module_member_tests;
#[cfg(test)]
mod is_vb_module_tests;
#[cfg(test)]
mod is_vb_value_bound_tests;
#[cfg(test)]
mod match_vb_type_member_read_tests;
#[cfg(test)]
mod parse_vb_type_member_read_tests;
#[cfg(test)]
mod read_through_tests;
#[cfg(test)]
mod vb_own_member_tests;
#[cfg(test)]
mod vb_type_owners_tests;
