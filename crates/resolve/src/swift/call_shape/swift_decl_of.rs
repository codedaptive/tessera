//! `swift_decl_of`: what the project declares a Swift type as.

use std::cell::RefCell;
use std::sync::{Arc, Weak};

use super::is_swift_owner_kind::is_swift_owner_kind;
use super::swift_head_of::swift_head_of;
use super::swift_std_supers::swift_std_supers;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::lru_memo::LruMemo;
use crate::objc::objc_system_super;
use ::shared::{Language, Node};

/// Answers one thread keeps. Each is a type name and its few supertypes; a project names a few thousand types at most,
/// and an evicted answer costs one walk of the type's declarations' heads.
const KEEP: usize = 4096;

/// What the project declares a Swift type as (fork `swiftDeclOf`): the supertypes and protocols every declaration and
/// extension of it names (after the standard library's own, `swift_std_supers`, or else the UIKit / AppKit
/// superclass), and whether any of them is the type itself rather than an extension of an outside one
/// (`extension Sequence`).
///
/// Each thread remembers the last `KEEP` answers, keyed by `type_name`. The fork's `SWIFT_DECLS`
/// (name-matcher.ts:7415-7438) keeps every answer, one unbounded map per context; the `KEEP` bound is the port's. An
/// entry holds a `Weak` to the declarations `ctx.shared_nodes_by_name` handed out for the name and is used only when
/// `ctx` hands out that very allocation again, so the answer is the one these declarations give: a new context, or a
/// re-read of the name, misses. The declarations' heads are read from their files' lines, which do not change within
/// one context. The weak count keeps the allocation's address from being reused while the entry lives, so the
/// resolver's `clear_caches` need not clear this memo.
pub(crate) fn swift_decl_of(type_name: &str, ctx: &dyn ResolutionContext) -> (Vec<String>, bool) {
    thread_local! {
        static ANSWERS: RefCell<LruMemo<(Weak<[Node]>, (Vec<String>, bool))>> = RefCell::new(LruMemo::new(KEEP));
    }
    let decls = ctx.shared_nodes_by_name(type_name);
    let hit = ANSWERS.with(|memo| memo.borrow_mut().get(type_name));
    if let Some((witness, answer)) = hit {
        if std::ptr::addr_eq(Weak::as_ptr(&witness), Arc::as_ptr(&decls)) {
            return answer;
        }
    }
    let answer = decl_of(type_name, &decls, ctx);
    ANSWERS.with(|memo| memo.borrow_mut().insert(type_name, (Arc::downgrade(&decls), answer.clone())));
    answer
}

/// `swift_decl_of`'s answer, read afresh from `decls`, the nodes named `type_name`.
fn decl_of(type_name: &str, decls: &[Node], ctx: &dyn ResolutionContext) -> (Vec<String>, bool) {
    let mut supers: Vec<String> = match swift_std_supers(type_name) {
        Some(std) => std.iter().map(|s| s.to_string()).collect(),
        None => objc_system_super(type_name)
            .map(String::from)
            .into_iter()
            .collect(),
    };
    let mut project_type = false;
    for decl in decls {
        if decl.language != Language::Swift || !is_swift_owner_kind(decl.kind) {
            continue;
        }
        let (head, extension) = swift_head_of(decl, ctx);
        supers.extend(head);
        project_type |= !extension;
    }
    (supers, project_type)
}
