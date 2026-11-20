//! How a bare Swift call is written, and what that lets it mean (fork name-matcher `swiftCallShape` through
//! `isSwiftCallTarget`, with `isSwiftStdNameKept` and `rustGoReceiverName`;
//! `sharesReceiverWord` is `name_match::shares_receiver_word`): the extractor keeps one receiver level, so the site is
//! read back to tell `min(a, b)`, `self.reset()`, `super.init()` and `axis.entries.removeAll()` apart.

mod is_swift_call_target;
mod is_swift_member_kind;
mod is_swift_owner_kind;
mod is_swift_std_name_kept;
mod is_swift_target_visible;
mod max_swift_types;
mod nearest_swift_members;
mod owner_of;
mod read_swift_call;
mod receiver_name;
mod swift_call;
mod swift_call_kind;
mod swift_call_site;
mod swift_call_site_admits;
mod swift_call_site_nearest;
mod swift_call_site_read;
mod swift_decl_of;
mod swift_declares_label;
mod swift_head_of;
mod swift_hierarchy_at;
mod swift_std_supers;
mod swift_type_closure;
pub(crate) use is_swift_std_name_kept::is_swift_std_name_kept;
pub use read_swift_call::read_swift_call;
pub use swift_call::SwiftCall;
pub use swift_call_kind::SwiftCallKind;
pub use swift_call_site::SwiftCallSite;
pub(crate) use swift_decl_of::swift_decl_of;
#[cfg(test)]
mod is_swift_call_target_tests;
#[cfg(test)]
mod is_swift_member_kind_tests;
#[cfg(test)]
mod is_swift_owner_kind_tests;
#[cfg(test)]
mod is_swift_std_name_kept_tests;
#[cfg(test)]
mod is_swift_target_visible_tests;
#[cfg(test)]
mod nearest_swift_members_tests;
#[cfg(test)]
mod owner_of_tests;
#[cfg(test)]
mod read_swift_call_tests;
#[cfg(test)]
mod receiver_name_tests;
#[cfg(test)]
mod swift_call_site_admits_tests;
#[cfg(test)]
mod swift_call_site_nearest_tests;
#[cfg(test)]
mod swift_call_site_read_tests;
#[cfg(test)]
mod swift_decl_of_tests;
#[cfg(test)]
mod swift_declares_label_tests;
#[cfg(test)]
mod swift_head_of_tests;
#[cfg(test)]
mod swift_hierarchy_at_tests;
#[cfg(test)]
mod swift_std_supers_tests;
#[cfg(test)]
mod swift_type_closure_tests;
