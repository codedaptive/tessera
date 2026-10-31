//! Integration tests of the resolve lane's framework: a `ReferenceResolver` with the `JsImportResolver`, over a
//! `MemoryContext` of small files and the nodes an extractor makes for them (`support`). Ported from the fork's
//! resolution.test.ts, tsconfig path alias and re-export chain cases, path-alias-overlap, import-path-spelling,
//! commonjs-require-imports, import-default-as, named-reexport-module, catch-all-path-alias,
//! workspace-package-entries, workspace-nested-globs and import-emitted-specifier.
//!
//! Not ported, each for its reason:
//! - every `sync` case (`CodeGraph.sync`, sync-module-importers.test.ts, the sync halves of named-reexport-module and
//!   workspace-package-entries): they need the store and sync lanes, and module-importers.ts leaves this feature;
//! - tsconfig-baseurl-imports 329 (a lazily loaded route and the layout around it) and 421+ (sync): route synthesis and the
//!   store and sync lanes;
//! - the `.astro` page case of resolution.test.ts (#768) and every JSX-tag, route and `jsx-render` assertion: the
//!   template scans are per-framework features;
//! - Vue SFC barrel (#629): it repeats the Svelte barrel case with another file extension;
//! - import-type-modifier 76-163 (`$` bindings, a name imported from a package): they need receiver-type inference and
//!   the out-of-repo gate of the name matcher, both resolve-js-ts;
//! - `import { default as X }` extraction (import-default-as 25-56): ported as unit tests in src/resolve/import_text.

mod aliases;
mod base_url_apps;
mod catch_all;
mod commonjs;
mod default_imports;
mod member_chains;
mod named_re_exports;
mod path_spelling;
mod re_export_chains;
mod support;
mod workspace_entries;
mod workspace_nested;
