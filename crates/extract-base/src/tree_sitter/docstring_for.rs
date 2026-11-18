//! Combine configured preceding-comment selection with a language's body docstring.

use super::{filtered_docstring, ExtractorContext};
use ::tree_sitter::Node;

pub(crate) fn docstring_for(node: Node, ctx: &ExtractorContext) -> Option<String> {
    let anchor = ctx
        .extractor
        .hooks()
        .declaration_wrapper(node)
        .unwrap_or(node);
    let options = ctx.extractor.options();
    let flags = (
        options.docstring_skips_trailing_comments,
        options.docstring_skips_detached_comments,
        options.docstring_skips_directives,
    );
    let preceding = match flags {
        (false, false, false) => ::kernel::docstring::preceding_docstring_stepping_over(
            anchor,
            ctx.source,
            options.docstring_step_over,
        ),
        (true, true, true) if options.docstring_step_over.is_empty() => {
            ::kernel::docstring::preceding_go_doc_comment(anchor, ctx.source)
        }
        _ => filtered_docstring(anchor, &ctx.walk_source(), &options),
    };
    match (
        preceding,
        ctx.extractor.hooks().body_docstring(node, &ctx.walk_source()),
    ) {
        (Some(before), Some(body)) if !before.is_empty() && !body.is_empty() => {
            Some(format!("{before}\n\n{body}"))
        }
        (before, Some(body)) if !body.is_empty() => Some(body).or(before),
        (before, _) => before,
    }
}
