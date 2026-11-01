//! `match_fuzzy`: the last resort, one callable by the name alone.

use crate::resolve::context::ResolutionContext;
use crate::resolve::name_match::visibility::{is_lexically_reachable, is_visible_across_files};
use crate::resolve::objc::ObjcSite;
use crate::resolve::swift::call_shape::SwiftCallSite;
use crate::resolve::types::{same_language_family, ResolvedBy, ResolvedRef, UnresolvedRef};
use crate::shared::{EdgeKind, Node, NodeKind, ReferenceKind};

/// Whether `n` may be what `r` names on the fuzzy path: a function, method or class (an `instantiates` never makes a
/// method), passing the Objective-C site filters (`ObjcSite`: C call syntax, sends to `self`/`super`, a source
/// file's own C types and globals) and the Swift one (`SwiftCallSite`); a value reference stays in its language family.
fn admits(
    n: &Node,
    r: &UnresolvedRef,
    objc: &ObjcSite,
    swift: &SwiftCallSite,
    ctx: &dyn ResolutionContext,
) -> bool {
    let value_ref = matches!(
        r.reference_kind,
        ReferenceKind::Edge(EdgeKind::References) | ReferenceKind::FunctionRef
    );
    let made = r.reference_kind == ReferenceKind::Edge(EdgeKind::Instantiates);
    matches!(
        n.kind,
        NodeKind::Function | NodeKind::Method | NodeKind::Class
    ) && !(made && n.kind == NodeKind::Method)
        && objc.admits(n)
        && swift.admits(n, ctx)
        && (!value_ref || same_language_family(n.language, r.language))
}

/// Resolves by name as a last resort (fork `matchFuzzy`, its language-neutral part with the Swift and Objective-C
/// filters): of the admitted candidates, the reference's own language's if it has any, else all. Exactly one is taken,
/// at 0.5 (0.3 from another language), and only when the reference's file can name it (`is_visible_across_files`)
/// and its scope reaches it (`is_lexically_reachable`). Those checks sit on the one survivor, never on the set:
/// dropping an unreachable namesake from a crowd would leave a lone guess and hand it every call of the name (vite's
/// `resolve`, #1709).
///
/// Names are matched exactly, as the fork does for every case-sensitive language. Its other languages' filters (Rust,
/// Go, Python, Java, Kotlin, Dart, Ruby, CFML, VB.NET, C#, Scala, PHP, R, Solidity, C++ and the JS/TS guards) come
/// with their features, as does the case-insensitive lookup PHP, Pascal, CFML, COBOL and VB.NET need.
pub(crate) fn match_fuzzy(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<ResolvedRef> {
    let objc = ObjcSite::read(r, ctx);
    let swift = SwiftCallSite::read(r, ctx);
    let admitted: Vec<Node> = ctx
        .get_nodes_by_name(&r.reference_name)
        .into_iter()
        .filter(|n| admits(n, r, &objc, &swift, ctx))
        .collect();
    let own = admitted.iter().filter(|n| n.language == r.language).count();
    let mut pool = admitted
        .iter()
        .filter(|n| own == 0 || n.language == r.language);
    let (Some(only), None) = (pool.next(), pool.next()) else {
        return None;
    };
    if !is_visible_across_files(only, r, ctx) || !is_lexically_reachable(only, r, ctx) {
        return None;
    }
    let confidence = if only.language == r.language {
        0.5
    } else {
        0.3
    };
    Some(ResolvedRef::new(r, &only.id, confidence, ResolvedBy::Fuzzy))
}
