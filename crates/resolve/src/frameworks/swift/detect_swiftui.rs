//! SwiftUI import and literal Xcode project/workspace detection.

use crate::resolve::context::ResolutionContext;

pub(super) fn detect_swiftui(ctx: &dyn ResolutionContext) -> bool {
    let files = ctx.get_all_files();
    if files
        .iter()
        .filter(|file| file.ends_with(".swift"))
        .any(|file| {
            ctx.read_file(file)
                .is_some_and(|text| text.contains("import SwiftUI"))
        })
    {
        return true;
    }
    files
        .iter()
        .any(|file| file.ends_with(".xcodeproj") || file.ends_with(".xcworkspace"))
}
