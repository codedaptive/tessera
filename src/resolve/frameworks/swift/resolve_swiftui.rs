//! SwiftUI's ordered view, view-model and model conventions.

use crate::resolve::{
    context::ResolutionContext,
    frameworks::framework_result::framework_result,
    types::{ResolvedRef, UnresolvedRef},
};
use crate::shared::{Language, NodeKind};

pub(super) fn resolve_swiftui(
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    if r.language != Language::Swift {
        return None;
    }
    let name = &r.reference_name;
    if name.ends_with("View") && name.starts_with(|ch: char| ch.is_ascii_uppercase()) {
        if let Some(found) = framework_result(
            r,
            ctx,
            &[NodeKind::Struct],
            &["/Views/", "/View/", "/Screens/", "/Components/", "/UI/"],
            0.85,
        ) {
            return Some(found);
        }
    }
    if ["ViewModel", "Store", "Manager"]
        .iter()
        .any(|suffix| name.ends_with(suffix))
    {
        if let Some(found) = framework_result(
            r,
            ctx,
            &[NodeKind::Class],
            &[
                "/ViewModels/",
                "/ViewModel/",
                "/Stores/",
                "/Managers/",
                "/Services/",
            ],
            0.85,
        ) {
            return Some(found);
        }
    }
    if regex::Regex::new(r"^[A-Z][a-zA-Z]+$").ok()?.is_match(name) {
        return framework_result(
            r,
            ctx,
            &[NodeKind::Struct, NodeKind::Class],
            &["/Models/", "/Model/", "/Entities/", "/Domain/"],
            0.7,
        );
    }
    None
}
