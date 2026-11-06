//! UIKit detection reads only literal `.swift` indexed files.

use ::resolve_base::context::ResolutionContext;

pub(super) fn detect_uikit(ctx: &dyn ResolutionContext) -> bool {
    ctx.get_all_files()
        .iter()
        .filter(|file| file.ends_with(".swift"))
        .any(|file| {
            ctx.read_file(file).is_some_and(|text| {
                ["import UIKit", "UIViewController", "UIView"]
                    .iter()
                    .any(|needle| text.contains(needle))
            })
        })
}
