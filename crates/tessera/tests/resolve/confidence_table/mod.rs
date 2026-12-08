//! The confidence table (SPEC rule 51, MISSION Done 14): each resolution method, and each case inside one, gives its
//! edge the fork's fixed confidence (pin 4fdda779). One row per method and case: the value, how it was resolved, the
//! fork file:line it comes from and the Rust site that writes it, with the smallest project that reaches the case.
//! Most rows are indexed into a real store and resolved (`support::store_index`; the framework fixtures for a
//! framework row; `support::synth_index` for an Objective-C row). The Erlang, CFML and Pascal rows instead run a
//! hand-built `MemoryContext` through `ReferenceResolver`. In every case the edges of the row's strategy from the
//! row's file to its target must carry exactly the row's value.
//! Every row is run; the misses are reported together, one line each.
//!
//! Fork paths: IR = src/resolution/import-resolver.ts, NM = name-matcher.ts, IX = index.ts, `fw/` = frameworks/.
//! Rust paths: `r/` = crates/resolve/src/, `rb/` = crates/resolve-base/src/import_resolver/.

mod frameworks;
mod function_refs;
mod go;
mod imports;
mod names;
mod pascal_vbnet_swift;
mod receivers;
mod rust;

use crate::support::store_index::{store_index, StoreIndex};

/// One method and case of the table.
pub struct Row<'a> {
    /// The method's label in the table (`Import`, `QN`, `IM`, ...); `check` compares `by`, not this.
    pub method: &'a str,
    pub case: &'a str,
    /// The fork's confidence for the case.
    pub value: f64,
    /// The fork's `resolvedBy` text for the case (`import`, `qualified-name`, ...).
    pub by: &'a str,
    /// The fork's line, `NM:25161` style.
    pub fork: &'a str,
    /// The Rust line that writes the value, `r/name_match/...rs:48` style.
    pub rust: &'a str,
    /// The project: (path, content).
    pub files: &'a [(&'a str, &'a str)],
    /// The file the reference is written in.
    pub from: &'a str,
    /// The target's qualified name, or for a file target its path.
    pub target: &'a str,
    /// Whether the run asks the `JsImportResolver` first.
    pub imports: bool,
}

/// The (confidence, resolvedBy) of every edge in `index` from a node of `from` to `target`.
pub fn edges_to(index: &StoreIndex, from: &str, target: &str) -> Vec<(f64, String)> {
    let node = |id: &str| index.nodes.iter().find(|n| n.id == id);
    let mut seen: Vec<(f64, String)> = index
        .edges
        .iter()
        .filter(|e| node(&e.source).is_some_and(|n| n.file_path == from))
        .filter(|e| {
            node(&e.target).is_some_and(|n| {
                n.qualified_name == target || (n.kind == ::shared::NodeKind::File && n.file_path == target)
            })
        })
        .filter_map(|e| {
            let metadata = e.metadata.as_ref()?;
            Some((
                metadata.get("confidence").and_then(|v| v.as_f64())?,
                metadata.get("resolvedBy").and_then(|v| v.as_str())?.to_owned(),
            ))
        })
        .collect();
    seen.sort_by(|a, b| a.partial_cmp(b).expect("no NaN confidence"));
    seen.dedup();
    seen
}

/// A row's edges through a store run of its files.
pub fn store_found(row: &Row) -> Vec<(f64, String)> {
    edges_to(&store_index(row.files, row.imports, 10_000), row.from, row.target)
}

/// Runs every row through `found` and fails once, listing each row whose edges of its strategy are not exactly one
/// edge's worth of its value. An edge of another strategy to the same target (a handler named as a function value
/// beside its framework edge) is another row's case and is not counted here.
pub fn check(rows: &[Row], found: impl Fn(&Row) -> Vec<(f64, String)>) {
    let misses: Vec<String> = rows
        .iter()
        .filter_map(|row| {
            let seen = found(row);
            let values: Vec<f64> = seen.iter().filter(|(_, by)| by == row.by).map(|(v, _)| *v).collect();
            (values != [row.value]).then(|| {
                format!(
                    "{} / {}: want {} {} (fork {}, rust {}), saw {seen:?}",
                    row.method, row.case, row.value, row.by, row.fork, row.rust
                )
            })
        })
        .collect();
    assert!(misses.is_empty(), "{} of {} rows missed:\n{}", misses.len(), rows.len(), misses.join("\n"));
}
