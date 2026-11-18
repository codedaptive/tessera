//! `ObjcMemberScan`: the state of one file's Objective-C member scan.

use std::collections::HashMap;

use super::objc_class_members::ObjcClassMembers;
use super::objc_scan_state::ObjcScanState;

/// The fork's scan state (name-matcher.ts:8506-8522): the tables so far, the class being read and how. Read and
/// written line by line by `objc_scan_line` and the step functions it calls.
#[derive(Debug, Default)]
pub(super) struct ObjcMemberScan {
    pub(super) tables: HashMap<String, ObjcClassMembers>,
    /// The class being read; `None` outside any `@interface` / `@implementation`.
    pub(super) class: Option<String>,
    pub(super) in_interface: bool,
    /// `Some("")` for a class extension `@interface Name ()`, `Some(name)` for a category.
    pub(super) category: Option<String>,
    pub(super) state: ObjcScanState,
    /// The head's unclosed `<` and `(`.
    pub(super) open: i64,
    /// How many braces deep the ivar block is.
    pub(super) depth: i64,
    /// A `@property` declaration read so far, until its `;`.
    pub(super) property: Option<String>,
}
