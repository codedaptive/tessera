//! `MacroTimeline`: what one translation-unit walk learned of one macro.

/// The watched macro's define and undef events in root-file line order, each with whether the macro is defined after
/// it, and the root-file line from which nothing is known, `None` when the walk finished within its budget (fork
/// `Timeline`, cpp-macro-visibility.ts:39, holding the one name a watched walk follows).
pub(super) struct MacroTimeline {
    pub(super) events: Vec<(u32, Option<bool>)>,
    pub(super) cutoff: Option<u32>,
}
