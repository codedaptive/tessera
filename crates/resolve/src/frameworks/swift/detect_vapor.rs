//! Vapor detection checks the root manifest, then Swift imports.

use crate::resolve::context::ResolutionContext;

pub(super) fn detect_vapor(ctx: &dyn ResolutionContext) -> bool {
    if ctx
        .read_file("Package.swift")
        .is_some_and(|text| text.contains("vapor"))
    {
        return true;
    }
    ctx.get_all_files()
        .iter()
        .filter(|file| file.ends_with(".swift"))
        .any(|file| {
            ctx.read_file(file)
                .is_some_and(|text| text.contains("import Vapor"))
        })
}
