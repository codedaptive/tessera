//! VB.NET resolution: a member read through a receiver path (`AppSession.SessionId`, `x.Normal`, `Me._h.Title`,
//! `Win32.ShowWindowCommands.Show`), linked to the member its receiver's type declares or inherits (fork 4fdda779
//! vbnet-receivers.ts, `matchVbMemberRead`).

mod is_vb_member_read;
mod is_vb_module;
mod is_vb_path_call;
mod match_vb_member_read;
mod read_through;
pub(crate) mod binding;
pub(crate) mod call;
pub(crate) mod lookup;
pub(crate) mod receiver;
pub(crate) mod source;
pub(crate) mod types;
mod vb_member_path;
mod vb_value_kinds;
pub(crate) use is_vb_member_read::is_vb_member_read;
pub(crate) use is_vb_module::is_vb_module;
pub(crate) use is_vb_path_call::is_vb_path_call;
pub(crate) use match_vb_member_read::match_vb_member_read;
pub(crate) use read_through::read_through;
pub(crate) use vb_member_path::{vb_member_path, VbMemberPath};
pub(crate) use vb_value_kinds::VB_VALUE_KINDS;
#[cfg(test)]
mod is_vb_member_read_tests;
#[cfg(test)]
mod is_vb_module_tests;
#[cfg(test)]
mod is_vb_path_call_tests;
#[cfg(test)]
mod match_vb_member_read_tests;
#[cfg(test)]
mod read_through_tests;
#[cfg(test)]
mod vb_member_path_tests;
#[cfg(test)]
mod vb_receivers_zit_tests;
#[cfg(test)]
mod vb_test_support;
#[cfg(test)]
mod vb_value_kinds_tests;
