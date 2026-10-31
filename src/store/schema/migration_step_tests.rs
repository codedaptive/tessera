//! `MigrationStep`: the guarded column adds are the fork's v8 and v9, each guarding the column its SQL adds.

use super::{MigrationStep, MIGRATIONS};

#[test]
fn columns_are_added_only_where_the_fork_guards_them() {
    let guarded: Vec<(u32, &str, &str)> = MIGRATIONS
        .iter()
        .flat_map(|m| m.steps.iter().map(move |step| (m.version, step)))
        .filter_map(|(version, step)| match step {
            MigrationStep::AddColumnIfMissing { table, column, sql } => {
                assert!(sql.starts_with(&format!("ALTER TABLE {table} ADD COLUMN {column} ")));
                Some((version, *table, *column))
            }
            _ => None,
        })
        .collect();
    assert_eq!(
        guarded,
        [
            (8, "unresolved_refs", "status"),
            (8, "unresolved_refs", "name_tail"),
            (9, "files", "generated")
        ]
    );
}
