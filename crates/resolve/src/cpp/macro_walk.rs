//! `MacroWalk`: the state of one preprocessor walk of a C or C++ translation unit.

use std::collections::{HashMap, HashSet};

use super::cpp_macro_memo::CppMacroMemo;
use super::macro_walk_definition::MacroWalkDefinition;
use super::macro_walk_visit::MacroWalkVisit;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::shared::Language;

/// One walk following the `watched` macro alone (fork `walkTranslationUnit` in its watched mode,
/// cpp-macro-visibility.ts:284-405). `version` counts every change a later directive could observe (a definition,
/// a `#pragma once`, the function-like macro names), so a visit that changed nothing and is entered again the same
/// way at the same version is skipped (`visits`); `cuts` holds the files the recursion stack cut, which must still be
/// on the stack for such a repeat to hold. `budget` counts the directive events left; past it, `cutoff` is the
/// root-file line from which nothing is known. `events` is the watched macro's timeline.
pub(super) struct MacroWalk<'a> {
    pub(super) memo: &'a CppMacroMemo,
    pub(super) ctx: &'a dyn ResolutionContext,
    pub(super) imports: &'a JsImportResolver,
    pub(super) language: Language,
    pub(super) watched: &'a str,
    pub(super) definitions: HashMap<String, MacroWalkDefinition>,
    pub(super) scanning: HashSet<String>,
    pub(super) macro_names: HashSet<String>,
    pub(super) once: HashMap<String, Option<bool>>,
    pub(super) version: u64,
    pub(super) cuts: Vec<String>,
    pub(super) visits: HashMap<String, MacroWalkVisit>,
    pub(super) budget: i64,
    pub(super) cutoff: Option<u32>,
    pub(super) events: Vec<(u32, Option<bool>)>,
}
