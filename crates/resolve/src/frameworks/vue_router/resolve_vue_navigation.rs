//! `resolve_vue_navigation`: a Vue navigation call resolved to the routes it navigates to (fork
//! frameworks/vue-router.ts:501-554).

use super::{
    cached_vue_table::cached_vue_table, parse_vue_path_object::parse_vue_path_object,
    route_languages::ROUTE_LANGUAGES, route_name_in_expression::route_name_in_expression,
    vue_nav_verb::vue_nav_verb, VueRouterFramework,
};
use crate::frameworks::href::{nth_argument_text, parse_href_expression, read_href_via_local};
use crate::frameworks::route_table::{destinations_for_href, routes_for_file};
use ::resolve_base::context::{file_lines, ResolutionContext};
use ::resolve_base::types::{AlsoTarget, ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::EdgeKind;
use serde_json::{Map, Value};

/// :532: how far above the call its local is looked for when the enclosing node is unknown.
const LOCAL_LOOKBACK_LINES: u32 = 40;

/// The `navigates` resolution of a `calls` reference named for a navigation verb, in TypeScript, JavaScript or
/// Vue, in a file under an app with routes. The first argument is read from the source. A `{ name: … }` names the
/// route: an unknown name is `None`, never a path. Otherwise the argument is a path (a literal, a conditional, a
/// `{ path }` object, or a local `const` holding one), and every arm naming an app path (one starting with `/`) is a
/// target: the first is the resolution, the rest ride as `also_targets`, each with its own `href`. Confidence 0.95.
pub(super) fn resolve_vue_navigation(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    framework: &VueRouterFramework,
) -> Option<ResolvedRef> {
    let verb = vue_nav_verb(&r.reference_name)?;
    if !ROUTE_LANGUAGES.contains(&r.language) {
        return None;
    }
    let cache = cached_vue_table(framework, ctx);
    let routes = routes_for_file(&cache.1.routes, &r.file_path).filter(|routes| !routes.exact.is_empty())?;
    let lines = file_lines(ctx, &r.file_path)?;
    let arg = nth_argument_text(&lines, r.line, r.column, verb, 0)?;
    let navigates = |target: &str, href: &str, mut metadata: Map<String, Value>| {
        metadata.insert("href".to_string(), Value::from(href));
        metadata.insert("navMethod".to_string(), Value::from(verb));
        ResolvedRef {
            edge_kind: Some(EdgeKind::Navigates),
            metadata: Some(metadata),
            ..ResolvedRef::new(r, target, 0.95, ResolvedBy::Framework)
        }
    };
    if let Some(name) = route_name_in_expression(&arg) {
        // The by-name map of the app whose path table `routes_for_file` chose.
        let root = cache.1.routes.by_root.iter().find(|(_, table)| std::ptr::eq(*table, routes))?.0;
        let target = cache.1.by_name.get(root)?.get(&name)?;
        let by = Map::from_iter([("by".to_string(), Value::from("name"))]);
        return Some(navigates(&target.id, &name, by));
    }
    let href = parse_href_expression(&arg).or_else(|| parse_vue_path_object(&arg)).or_else(|| {
        let start = ctx
            .get_node_by_id(&r.from_node_id)
            .filter(|enclosing| enclosing.file_path == r.file_path)
            .map_or(r.line.saturating_sub(LOCAL_LOOKBACK_LINES).max(1), |enclosing| enclosing.start_line);
        read_href_via_local(&lines, r.line, r.column, verb, start)
    })?;
    let mut destinations = destinations_for_href(&href, routes).into_iter().filter(|d| d.href.path.starts_with('/'));
    let target = destinations.next()?;
    Some(ResolvedRef {
        also_targets: destinations
            .map(|d| AlsoTarget {
                target_node_id: d.node.id,
                metadata: Some(Map::from_iter([
                    ("href".to_string(), Value::from(d.href.display)),
                    ("navMethod".to_string(), Value::from(verb)),
                ])),
            })
            .collect(),
        ..navigates(&target.node.id, &target.href.display, Map::new())
    })
}
