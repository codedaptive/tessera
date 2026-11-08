//! `#include <stdio.h>` imports `stdio.h`, `#include "myheader.h"` imports `myheader.h`; anything else is declined
//! (the C and C++ extractors' identical `extractImport`, c-cpp.ts at 4fdda779).

use super::js_trimmed::js_trimmed;
use ::extract_base::tree_sitter::{ImportHookOutcome, ImportInfo};
use ::tree_sitter::Node;

pub(super) fn c_include_import(node: Node, source: &str) -> ImportHookOutcome {
    let signature = js_trimmed(&source[node.byte_range()]).to_string();
    let named: Vec<Node> = node.named_children(&mut node.walk()).collect();
    let module_name = if let Some(lib) = named.iter().find(|c| c.kind() == "system_lib_string") {
        let text = &source[lib.byte_range()];
        let text = text.strip_prefix('<').unwrap_or(text);
        text.strip_suffix('>').unwrap_or(text).to_string()
    } else {
        let content = named
            .iter()
            .find(|c| c.kind() == "string_literal")
            .and_then(|literal| {
                literal.named_children(&mut literal.walk()).find(|c| c.kind() == "string_content")
            });
        let Some(content) = content else {
            return ImportHookOutcome::Declined;
        };
        source[content.byte_range()].to_string()
    };
    ImportHookOutcome::Handled(ImportInfo { module_name, signature, handled_refs: false })
}
