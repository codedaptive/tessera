//! A SvelteKit `goto` or `redirect` call resolved to the pages it navigates to (fork
//! frameworks/sveltekit-router.ts:144-180).

use super::{
    cached_sveltekit_table::cached_sveltekit_table, nav_languages::NAV_LANGUAGES,
    sveltekit_href_argument::sveltekit_href_argument, SveltekitRouterFramework,
};
use crate::frameworks::href::{nth_argument_text, parse_href_expression, read_href_via_local};
use crate::frameworks::route_table::{destinations_for_href, routes_for_file};
use ::resolve_base::context::{file_lines, ResolutionContext};
use ::resolve_base::types::{AlsoTarget, ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{EdgeKind, ReferenceKind};
use serde_json::{Map, Value};

/// How far above a `goto` its local is looked for when the enclosing node is unknown (:160).
const LOCAL_LOOKBACK_LINES: u32 = 40;

/// The `navigates` resolution of a navigation call: only a `calls` reference (an import of `redirect` is not a
/// navigation) in TypeScript, JavaScript or Svelte, in a file under an app with pages. The destination argument is
/// read from the source (for `goto`, through a local `const` when it is not a literal) and matched against that
/// app's routes. Every arm of a conditional that names a page is a target: the first is the resolution, the rest
/// ride as `also_targets`, each with its own `href`. Confidence 0.95; `None` when no page is named.
pub(super) fn resolve_sveltekit_navigation(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    framework: &SveltekitRouterFramework,
) -> Option<ResolvedRef> {
    if r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return None;
    }
    let arg_index = sveltekit_href_argument(&r.reference_name)?;
    if !NAV_LANGUAGES.contains(&r.language) {
        return None;
    }
    let cache = cached_sveltekit_table(framework, ctx);
    let routes = routes_for_file(&cache.1, &r.file_path).filter(|routes| !routes.exact.is_empty())?;
    let lines = file_lines(ctx, &r.file_path)?;
    let arg = nth_argument_text(&lines, r.line, r.column, &r.reference_name, arg_index)?;
    let href = parse_href_expression(&arg).or_else(|| {
        if arg_index != 0 {
            return None;
        }
        let start = ctx
            .get_node_by_id(&r.from_node_id)
            .filter(|enclosing| enclosing.file_path == r.file_path)
            .map_or(r.line.saturating_sub(LOCAL_LOOKBACK_LINES).max(1), |enclosing| enclosing.start_line);
        read_href_via_local(&lines, r.line, r.column, &r.reference_name, start)
    })?;
    let mut destinations = destinations_for_href(&href, routes).into_iter();
    let target = destinations.next()?;
    Some(ResolvedRef {
        edge_kind: Some(EdgeKind::Navigates),
        metadata: Some(nav_metadata(&target.href.display, &r.reference_name)),
        also_targets: destinations
            .map(|d| AlsoTarget {
                target_node_id: d.node.id,
                metadata: Some(nav_metadata(&d.href.display, &r.reference_name)),
            })
            .collect(),
        ..ResolvedRef::new(r, &target.node.id, 0.95, ResolvedBy::Framework)
    })
}

/// The edge metadata of one destination: the arm's href as written and the call's name.
fn nav_metadata(href: &str, method: &str) -> Map<String, Value> {
    let mut metadata = Map::new();
    metadata.insert("href".into(), href.into());
    metadata.insert("navMethod".into(), method.into());
    metadata
}
