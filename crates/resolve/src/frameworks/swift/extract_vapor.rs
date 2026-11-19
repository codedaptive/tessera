//! Vapor extraction runs use-routes, on-routes and closure-routes in fork discovery order, stamping every route
//! with `updated_at`.

use super::{
    vapor_closure_routes::vapor_closure_routes, vapor_group_prefixes::vapor_group_prefixes,
    vapor_on_routes::vapor_on_routes, vapor_receiver_types::vapor_receiver_types,
    vapor_use_routes::vapor_use_routes,
};
use crate::frameworks::FrameworkExtractionResult;
use ::strip_comments::strip_comments::strip_comments_for_regex;
use ::strip_comments::strip_comments::CommentLang;

pub(super) fn extract_vapor(file: &str, content: &str, updated_at: i64) -> FrameworkExtractionResult {
    if !file.ends_with(".swift") {
        return FrameworkExtractionResult::default();
    }
    let safe = strip_comments_for_regex(content, CommentLang::Swift);
    let groups = vapor_group_prefixes(&safe);
    let receivers = vapor_receiver_types(&safe);
    // Keep pass order rather than globally sorting by source location: it also determines reference discovery order.
    let mut result = vapor_use_routes(file, content, &safe, &groups, &receivers, updated_at);
    for batch in [
        vapor_on_routes(file, content, &safe, &groups, &receivers, updated_at),
        vapor_closure_routes(file, content, &safe, &groups, updated_at),
    ] {
        result.nodes.extend(batch.nodes);
        result.references.extend(batch.references);
    }
    result
}
