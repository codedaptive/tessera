//! Objective-C by-name matching (fork name-matcher `objcCallShape`, `objcHierarchyAt`, `isObjcSelfSendTarget`,
//! `objcSupertypesOf`, `OBJC_SYSTEM_SUPERS`, `isObjcFileLocalElsewhere`): what a bare name's site lets it mean. A
//! message to `self` or `super` stays in the sender's class hierarchy, C call syntax never names a method, and a
//! source file's own C types and globals stay its own. A receiver's class or property type reaches a method's owner
//! up its superclasses (fork `objcReceiverReaches`, `objcPropertyTypes`). And the class a message's receiver is
//! declared as when it is an instance variable or a property of the class around the call (fork
//! `objcMemberReceiverType`, `objcFileMembers`, `objcClassFiles`).

mod is_c_source_file;
mod is_objc_file_local_elsewhere;
mod is_objc_self_send_target;
mod objc_call_shape;
mod objc_class_files;
mod objc_class_head;
mod objc_class_members;
mod objc_declared_property_types;
mod objc_file_members;
mod objc_head_line;
mod objc_hierarchy_at;
mod objc_ivar_line;
mod objc_ivar_type;
mod objc_member_ivars;
mod objc_member_property;
mod objc_member_receiver_type;
mod objc_member_scan;
mod objc_member_type;
mod objc_property_line;
mod objc_property_type;
mod objc_receiver_reaches;
mod objc_scan_line;
mod objc_scan_state;
mod objc_shape;
mod objc_site;
mod objc_site_admits;
mod objc_site_read;
mod objc_supertypes_of;
mod objc_synthesized;
mod objc_system_super;
pub(crate) use is_c_source_file::is_c_source_file;
pub(crate) use is_objc_file_local_elsewhere::is_objc_file_local_elsewhere;
pub use objc_call_shape::objc_call_shape;
pub(crate) use objc_receiver_reaches::objc_receiver_reaches;
pub(crate) use objc_member_receiver_type::objc_member_receiver_type;
pub use objc_shape::ObjcShape;
pub use objc_site::ObjcSite;
pub(crate) use objc_system_super::objc_system_super;
#[cfg(test)]
mod is_c_source_file_tests;
#[cfg(test)]
mod is_objc_file_local_elsewhere_tests;
#[cfg(test)]
mod is_objc_self_send_target_tests;
#[cfg(test)]
mod objc_call_shape_tests;
#[cfg(test)]
mod objc_class_files_tests;
#[cfg(test)]
mod objc_class_head_tests;
#[cfg(test)]
mod objc_class_members_tests;
#[cfg(test)]
mod objc_declared_property_types_tests;
#[cfg(test)]
mod objc_file_members_tests;
#[cfg(test)]
mod objc_head_line_tests;
#[cfg(test)]
mod objc_hierarchy_at_tests;
#[cfg(test)]
mod objc_ivar_line_tests;
#[cfg(test)]
mod objc_ivar_type_tests;
#[cfg(test)]
mod objc_member_ivars_tests;
#[cfg(test)]
mod objc_member_property_tests;
#[cfg(test)]
mod objc_member_receiver_type_tests;
#[cfg(test)]
mod objc_member_scan_tests;
#[cfg(test)]
mod objc_member_type_tests;
#[cfg(test)]
mod objc_property_line_tests;
#[cfg(test)]
mod objc_property_type_tests;
#[cfg(test)]
mod objc_receiver_reaches_tests;
#[cfg(test)]
mod objc_scan_line_tests;
#[cfg(test)]
mod objc_scan_state_tests;
#[cfg(test)]
mod objc_site_admits_tests;
#[cfg(test)]
mod objc_site_read_tests;
#[cfg(test)]
mod objc_supertypes_of_tests;
#[cfg(test)]
mod objc_synthesized_tests;
#[cfg(test)]
mod objc_system_super_tests;
