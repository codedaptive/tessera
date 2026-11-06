//! `rust_self_wrapper`: explicit self types retain their wrapper for lookup.

use crate::resolve::rust::types::rust_captures;
use crate::shared::Node;

pub(crate) fn rust_self_wrapper(method: &Node) -> Option<String> {
    Some(rust_captures(r"^\(\s*(?:mut\s+)?self\s*:\s*(?:&\s*(?:'\w+\s+)?(?:mut\s+)?)?(?:(?:std|core|alloc)\s*::\s*\w+\s*::\s*)?(Pin|Box|Rc|Arc)\s*<", method.signature.as_deref()?)?[1].clone())
}
