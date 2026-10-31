//! `TailRewrite`: each rewrite's queries have the shape its documentation promises a store.

use super::{MigrationStep, TailRewrite, MIGRATIONS};

fn rewrites() -> Vec<(u32, TailRewrite)> {
    MIGRATIONS
        .iter()
        .flat_map(|m| m.steps.iter().map(move |step| (m.version, step)))
        .filter_map(|(version, step)| match step {
            MigrationStep::RewriteTails(rewrite) => Some((version, *rewrite)),
            _ => None,
        })
        .collect()
}

#[test]
fn the_rewrites_are_v12_to_v14() {
    let versions: Vec<u32> = rewrites().iter().map(|(version, _)| *version).collect();
    assert_eq!(versions, [12, 13, 14]);
}

#[test]
fn the_select_returns_the_columns_the_rewrite_reads_in_order() {
    for (version, rewrite) in rewrites() {
        let mut columns = vec!["id", "reference_name"];
        if rewrite.reference_kind.is_none() {
            columns.push("reference_kind");
        }
        if rewrite.only_when_changed {
            columns.push("name_tail");
        }
        let expected = format!("SELECT {} FROM unresolved_refs", columns.join(", "));
        assert!(
            rewrite.select_sql.starts_with(&expected),
            "v{version}: {}",
            rewrite.select_sql
        );
        assert_eq!(
            rewrite.update_sql,
            "UPDATE unresolved_refs SET name_tail = ? WHERE id = ?"
        );
    }
}
