//! `TailRewrite::new_tail` on the rows the fork's schema v12, v13 and v14 tests park and migrate.

use super::{MigrationStep, TailRewrite, MIGRATIONS};

fn rewrite(version: u32) -> TailRewrite {
    let migration = MIGRATIONS
        .iter()
        .find(|m| m.version == version)
        .expect("present");
    migration
        .steps
        .iter()
        .find_map(|step| match step {
            MigrationStep::RewriteTails(rewrite) => Some(*rewrite),
            _ => None,
        })
        .expect("a tail rewrite")
}

#[test]
fn v12_rewrites_every_selected_import_to_its_path_stem() {
    let v12 = rewrite(12);
    assert_eq!(
        v12.new_tail("package:app/b.dart", None, None).as_deref(),
        Some("b")
    );
    assert_eq!(v12.new_tail("./foo", None, None).as_deref(), Some("foo"));
    // Every selected row is written, an unchanged tail included: the fork's v12 has no comparison.
    assert_eq!(
        v12.new_tail("inc/db.php", None, Some("db")).as_deref(),
        Some("db")
    );
}

#[test]
fn v13_rewrites_a_path_reference_to_its_file_name_and_skips_an_unchanged_one() {
    let v13 = rewrite(13);
    assert_eq!(
        v13.new_tail("snippets/price.liquid", None, Some("liquid"))
            .as_deref(),
        Some("price.liquid")
    );
    assert_eq!(
        v13.new_tail("sections/icon.logo.liquid", None, Some("liquid"))
            .as_deref(),
        Some("icon.logo.liquid")
    );
    assert_eq!(
        v13.new_tail("snippets/price.liquid", None, Some("price.liquid")),
        None
    );
}

#[test]
fn v14_reads_each_rows_kind_and_parks_route_modules() {
    let v14 = rewrite(14);
    let cases = [
        (
            "lazy-import:./pages/Team",
            "references",
            "/pages/Team",
            Some("module:Team"),
        ),
        (
            "layout:lazy-import:./layouts/Shell",
            "references",
            "/layouts/Shell",
            Some("module:Shell"),
        ),
        (
            "lazy-import:./pages/About.tsx",
            "references",
            "About.tsx",
            Some("module:About"),
        ),
        (
            "import:@/views/Login#Login",
            "calls",
            "@/views/Login#Login",
            Some("module:Login"),
        ),
        (
            "layout:import:@/layout/index.vue#index",
            "references",
            "vue#index",
            Some("module:index"),
        ),
        (
            "import:./home/home.component#HomeComponent",
            "references",
            "component#HomeComponent",
            Some("module:home"),
        ),
        // Selected (it starts with `layout:`), but its tail does not change.
        ("layout:MainLayout", "references", "MainLayout", None),
    ];
    for (name, kind, old, expected) in cases {
        assert_eq!(
            v14.new_tail(name, Some(kind), Some(old)).as_deref(),
            expected,
            "{name}"
        );
    }
}

#[test]
fn a_replayed_rewrite_changes_nothing() {
    for version in [13, 14] {
        let rewrite = rewrite(version);
        for (name, kind) in [
            ("snippets/price.liquid", "references"),
            ("lazy-import:./pages/Team", "references"),
        ] {
            let once = rewrite
                .new_tail(name, Some(kind), None)
                .expect("first pass writes");
            assert_eq!(
                rewrite.new_tail(name, Some(kind), Some(&once)),
                None,
                "v{version} {name}"
            );
        }
    }
}

#[test]
fn the_fixed_kind_wins_over_the_rows_kind() {
    let v12 = rewrite(12);
    assert_eq!(
        v12.new_tail("./pages/Team", Some("calls"), None).as_deref(),
        Some("Team")
    );
}
