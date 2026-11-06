//! Objective-C by-name matching (fork name-matcher `objcCallShape`, `objcHierarchyAt`, `isObjcSelfSendTarget`,
//! `objcSupertypesOf`, `OBJC_SYSTEM_SUPERS`, `isObjcFileLocalElsewhere`): what a bare name's site lets it mean. A
//! message to `self` or `super` stays in the sender's class hierarchy, C call syntax never names a method, and a
//! source file's own C types and globals stay its own.

mod is_objc_file_local_elsewhere;
mod is_objc_self_send_target;
mod objc_call_shape;
mod objc_hierarchy_at;
mod objc_shape;
mod objc_site;
mod objc_site_admits;
mod objc_site_read;
mod objc_supertypes_of;
mod objc_system_super;

pub(crate) use is_objc_file_local_elsewhere::is_objc_file_local_elsewhere;
pub use objc_call_shape::objc_call_shape;
pub use objc_shape::ObjcShape;
pub use objc_site::ObjcSite;
pub(crate) use objc_system_super::objc_system_super;

#[cfg(test)]
mod is_objc_file_local_elsewhere_tests;
#[cfg(test)]
mod is_objc_self_send_target_tests;
#[cfg(test)]
mod objc_call_shape_tests;
#[cfg(test)]
mod objc_hierarchy_at_tests;
#[cfg(test)]
mod objc_site_admits_tests;
#[cfg(test)]
mod objc_site_read_tests;
#[cfg(test)]
mod objc_supertypes_of_tests;
#[cfg(test)]
mod objc_system_super_tests;
