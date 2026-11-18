//! `ObjcScanState`: where an Objective-C member scan is in a class declaration.

/// Where a class declaration is (fork name-matcher.ts:8514-8518): its head until the first code after it, its ivar
/// block, or past both.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub(super) enum ObjcScanState {
    Head,
    Ivars,
    #[default]
    Body,
}
