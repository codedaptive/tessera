//! `swift_decl_of`: what the project declares a Swift type as.

use super::is_swift_owner_kind::is_swift_owner_kind;
use super::swift_head_of::swift_head_of;
use super::swift_std_supers::swift_std_supers;
use crate::resolve::context::ResolutionContext;
use crate::resolve::objc::objc_system_super;
use crate::shared::Language;

/// What the project declares a Swift type as (fork `swiftDeclOf`): the supertypes and protocols every declaration and
/// extension of it names (after the standard library's own, `swift_std_supers`, or else the UIKit / AppKit
/// superclass), and whether any of them is the type itself rather than an extension of an outside one
/// (`extension Sequence`).
pub(crate) fn swift_decl_of(type_name: &str, ctx: &dyn ResolutionContext) -> (Vec<String>, bool) {
    let mut supers: Vec<String> = match swift_std_supers(type_name) {
        Some(std) => std.iter().map(|s| s.to_string()).collect(),
        None => objc_system_super(type_name)
            .map(String::from)
            .into_iter()
            .collect(),
    };
    let mut project_type = false;
    for decl in ctx.get_nodes_by_name(type_name) {
        if decl.language != Language::Swift || !is_swift_owner_kind(decl.kind) {
            continue;
        }
        let (head, extension) = swift_head_of(&decl, ctx);
        supers.extend(head);
        project_type |= !extension;
    }
    (supers, project_type)
}
