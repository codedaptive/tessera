//! `NodeCatalog::refresh`: loading the catalog from a real index, and again only after a write.

use super::node_catalog::NodeCatalog;
use super::rank_fixture::{node, RankIndex};
use crate::shared::Node;
use crate::store::Store;

#[test]
fn loads_every_page_in_row_order_and_reloads_only_after_a_commit() {
    // More than one page (5,000 rows) so the keyset paging is exercised.
    let nodes: Vec<Node> = (0..5_003)
        .map(|i| {
            node(
                &format!("n{i}"),
                &format!("name{i}"),
                &format!("f{}.rs", i / 1000),
            )
        })
        .collect();
    let index = RankIndex::new("catalog-refresh", &nodes, false);
    let mut catalog = NodeCatalog::default();
    catalog.refresh(&index.store).unwrap();
    assert_eq!(catalog.rows.len(), 5_003);
    assert!(catalog.rows.windows(2).all(|w| w[0].row_id < w[1].row_id));
    assert_eq!(catalog.rows[5_002].id, "n5002");
    let loaded_at = catalog.revision;
    assert_eq!(loaded_at, Some(index.store.revision().unwrap()));
    catalog.refresh(&index.store).unwrap();
    assert_eq!(catalog.revision, loaded_at);
    index.write_more(&[node("late", "lately", "g.rs")]);
    catalog.refresh(&index.store).unwrap();
    assert_ne!(catalog.revision, loaded_at);
    assert_eq!(catalog.rows.last().unwrap().id, "late");
    assert_eq!(catalog.by_name["lately"].len(), 1);
}

#[test]
fn live_segments_follow_each_committed_add_and_delete() {
    let index = RankIndex::new(
        "catalog-live-segments",
        &[node("p", "ParseConfig", "a.rs")],
        false,
    );
    let mut catalog = NodeCatalog::default();
    catalog.refresh(&index.store).unwrap();
    assert!(catalog.live_segments.contains_key("parse"));
    index.write_more(&[node("w", "WidgetFactory", "b.rs")]);
    catalog.refresh(&index.store).unwrap();
    assert_eq!(
        catalog.live_segments["factory"],
        vec!["WidgetFactory".to_string()]
    );
    let writer = Store::open_writer(&index.dir.join("tessera.db")).unwrap();
    assert_eq!(writer.delete_file_rows("a.rs").unwrap(), 1);
    writer.close().unwrap();
    catalog.refresh(&index.store).unwrap();
    assert!(!catalog.live_segments.contains_key("parse"));
    assert_eq!(
        catalog.live_segments["widget"],
        vec!["WidgetFactory".to_string()]
    );
}
