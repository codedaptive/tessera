//! The ASP.NET framework resolver (fork 4fdda779 src/resolution/frameworks/csharp.ts:13-138).

use super::detect_aspnet::detect_aspnet;
use super::resolve_aspnet::resolve_aspnet;
use crate::frameworks::FrameworkResolver;
use crate::rust::RustMemo;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::{ResolvedRef, UnresolvedRef};
use ::shared::Language;

pub(crate) struct AspnetFramework;

impl FrameworkResolver for AspnetFramework {
    fn name(&self) -> &str {
        "aspnet"
    }
    fn languages(&self) -> Option<&[Language]> {
        Some(&[Language::Csharp])
    }
    // csharp.ts:15-18: a Razor page's names (`@model CheckoutModel`, a component tag) resolve by the same rules.
    fn resolve_languages(&self) -> Option<&[Language]> {
        Some(&[Language::Csharp, Language::Razor])
    }
    fn detect(&self, ctx: &dyn ResolutionContext) -> Result<bool, String> {
        Ok(detect_aspnet(ctx))
    }
    fn resolve(&self, r: &UnresolvedRef, ctx: &dyn ResolutionContext, _rust: &RustMemo) -> Option<ResolvedRef> {
        resolve_aspnet(r, ctx)
    }
}
