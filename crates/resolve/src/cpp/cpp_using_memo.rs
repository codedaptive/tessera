//! `CppUsingMemo`: the lines of each C or C++ file's `using`s, read once for one resolver.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// `using_lines` of each file, by path (the fork's per-context `USINGS`, cpp-supertypes.ts:466). A resolver owns one;
/// `clear` drops it, as the fork's `clearCppSupertypeMemos` (:469-473) drops `USINGS`.
#[derive(Default)]
pub(crate) struct CppUsingMemo {
    pub(super) lines: RefCell<HashMap<String, Rc<[usize]>>>,
}
