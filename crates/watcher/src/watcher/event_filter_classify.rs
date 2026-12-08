//! `EventFilter::classify`: what a changed file means to the watcher.

use super::event_filter::EventFilter;
use super::is_always_ignored::is_always_ignored;
use super::path_verdict::PathVerdict;
use ::source_files::is_source_file;

impl EventFilter {
    /// The fork's `handleChange` filters, in its order, for a root-relative file path. The names `is_scope_file` gives are
    /// the scope files; this order counts a nested `.gitignore` only inside the scope:
    /// - `.git/info/exclude` feeds the scope, so it is a scope file although `.git/` is otherwise always ignored;
    /// - `.git/` and the data folders of the index kept in the settings' `index_folder` are always ignored;
    /// - the root `codegraph.json` and `.gitignore` are scope files before the scope is asked, so an `exclude`
    ///   pattern that covers them (`*.json`, `.*`) cannot hide their own edits;
    /// - a nested `.gitignore` is a scope file only inside the scope, so the thousands an `npm install` writes under
    ///   an ignored `node_modules/` cause no rebuild;
    /// - then the source-file test, with the project's extension overrides.
    pub(super) fn classify(&self, rel: &str) -> PathVerdict {
        if rel == ".git/info/exclude" {
            return PathVerdict::ScopeFile;
        }
        if is_always_ignored(rel, &self.config.index_folder) {
            return PathVerdict::Ignored;
        }
        if rel == "codegraph.json" || rel == ".gitignore" {
            return PathVerdict::ScopeFile;
        }
        if self.scope.ignores(rel) {
            return PathVerdict::Ignored;
        }
        if rel.ends_with("/.gitignore") {
            return PathVerdict::ScopeFile;
        }
        if is_source_file(rel, Some(&self.config.overrides), Some(&self.root)) {
            PathVerdict::Source
        } else {
            PathVerdict::NonSource
        }
    }
}
