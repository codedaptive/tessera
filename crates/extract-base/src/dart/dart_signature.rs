//! getSignature, fork 4fdda779 languages/dart.ts:667-688.

use super::dart_child::dart_child;
use super::dart_inner_signature::dart_inner_signature;
use super::is_dart_bodiless_ctor::is_dart_bodiless_ctor;
use crate::is_js_whitespace;
use ::tree_sitter::Node;

/// The return type as written, a space, then the parameter list as written; None when the signature has
/// neither. A bodiless constructor has no return type: the type a redirecting factory names is its target.
pub(super) fn dart_signature(node: Node, source: &str) -> Option<String> {
    let sig = dart_inner_signature(node);
    let params = dart_child(sig, "formal_parameter_list");
    let returns = if is_dart_bodiless_ctor(sig.kind()) {
        None
    } else {
        sig.named_children(&mut sig.walk()).find(|c| matches!(c.kind(), "type_identifier" | "void_type"))
    };
    if params.is_none() && returns.is_none() {
        return None;
    }
    let mut written = String::new();
    if let Some(returns) = returns {
        written.push_str(&source[returns.byte_range()]);
        written.push(' ');
    }
    if let Some(params) = params {
        written.push_str(&source[params.byte_range()]);
    }
    Some(written.trim_matches(is_js_whitespace).to_string()).filter(|s| !s.is_empty())
}
